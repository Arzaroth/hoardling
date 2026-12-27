import 'dart:async';
import 'dart:convert';

import 'package:flutter/foundation.dart' show mapEquals;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'dragon.dart';
import 'model.dart';
import 'theme.dart';

class Protection extends StatefulWidget {
  const Protection({
    required this.storage,
    required this.bankIds,
    required this.builder,
    this.onLock,
    this.onClose,
    super.key,
  });

  final MethodChannel storage;
  final Set<String> bankIds;
  final VoidCallback? onLock;
  final VoidCallback? onClose;
  final Widget Function(BuildContext, Access) builder;

  @override
  Access createState() => Access();
}

class Access extends State<Protection> with WidgetsBindingObserver {
  bool locked = true;
  Timer? _inputDeadline;
  bool get pausedSignIn => locked && _inputDeadline != null;
  bool checkingReturn = false;
  bool get showLockScreen => locked && !pausedSignIn;
  bool enabled = false;
  bool busy = false;
  String? error;
  int _generation = 0;
  final _readings = <String, Reading>{};

  Reading? saved(String id) => _readings[id];

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    _check();
  }

  @override
  void dispose() {
    _inputDeadline?.cancel();
    widget.onClose?.call();
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.detached) {
      widget.onClose?.call();
      return;
    }
    if (state == AppLifecycleState.resumed && checkingReturn) {
      _resumeInput();
      return;
    }
    if (!enabled && !busy) return;
    if (state != AppLifecycleState.hidden &&
        state != AppLifecycleState.paused) {
      return;
    }
    if (checkingReturn) {
      _generation++;
    } else if (_inputDeadline != null && !locked) {
      SystemChannels.textInput.invokeMethod<void>('TextInput.hide').ignore();
      _generation++;
      setState(() {
        locked = true;
        checkingReturn = true;
      });
    } else if (!pausedSignIn || busy) {
      _lock(preserveInput: _inputDeadline != null);
    }
  }

  Future<void> _resumeInput() async {
    final generation = ++_generation;
    bool allowed;
    try {
      allowed = await widget.storage.invokeMethod<bool>('resumeInput') == true;
    } catch (_) {
      allowed = false;
    }
    if (!mounted || generation != _generation) return;
    if (!allowed) {
      _lock(preserveInput: true);
      return;
    }
    setState(() {
      locked = false;
      checkingReturn = false;
    });
  }

  void _input(bool active) {
    widget.storage.invokeMethod<void>('input', active).ignore();
  }

  Future<T?> duringInput<T>(Future<T?> Function() show) async {
    if (locked) return null;
    final deadline = Timer(const Duration(minutes: 5), lock);
    _inputDeadline = deadline;
    _input(true);
    try {
      final result = await show();
      if (!mounted || _inputDeadline != deadline) return null;
      if (locked) {
        lock();
        return null;
      }
      return result;
    } finally {
      deadline.cancel();
      if (_inputDeadline == deadline) {
        _inputDeadline = null;
        _input(false);
      }
    }
  }

  void lock() => _lock(preserveInput: false);

  void _lock({required bool preserveInput}) {
    if (!preserveInput) {
      _inputDeadline?.cancel();
      _inputDeadline = null;
      widget.onLock?.call();
    }
    _generation++;
    _readings.clear();
    setState(() {
      locked = true;
      checkingReturn = false;
      busy = false;
      error = null;
    });
    widget.storage.invokeMethod<void>('lock').ignore();
    if (!enabled) _check();
  }

  Future<void> _check() => _run(() async {
    final required = await widget.storage.invokeMethod<bool>('requiresUnlock');
    return () {
      enabled = required!;
      locked = required;
    };
  });

  Uint8List get _encoded => utf8.encode(jsonEncode(_readings));

  void record(String id, Reading reading) {
    if (locked) return;
    _readings[id] = reading;
    if (enabled) _save();
  }

  Future<void> _save() async {
    final generation = _generation;
    try {
      await widget.storage.invokeMethod<void>('save', _encoded);
      if (mounted && _generation == generation && error != null) {
        setState(() => error = null);
      }
    } catch (_) {
      if (mounted && _generation == generation) {
        setState(() => error = 'Could not save this update on your phone.');
      }
    }
  }

  Future<void> enable() => _run(() async {
    final initial = Map.of(_readings);
    await widget.storage.invokeMethod<void>('enable', _encoded);
    return () {
      enabled = true;
      if (!mapEquals(initial, _readings)) _save();
    };
  });

  Future<void> unlock() => _run(() async {
    final bytes = await widget.storage.invokeMethod<Uint8List>('unlock');
    final decoded = jsonDecode(utf8.decode(bytes!)) as Map<String, dynamic>;
    decoded.removeWhere((id, _) => !widget.bankIds.contains(id));
    final readings = decoded.map(
      (id, value) =>
          MapEntry(id, Reading.fromJson(value as Map<String, Object?>)),
    );
    return () {
      _readings.addAll(readings);
      locked = false;
      if (_inputDeadline != null) _input(true);
    };
  });

  Future<void> erase() => _run(() async {
    widget.onClose?.call();
    await widget.storage.invokeMethod<void>('erase');
    return () {
      enabled = false;
      locked = false;
    };
  });

  Future<void> _run(Future<VoidCallback> Function() action) async {
    if (busy) return;
    final generation = _generation;
    setState(() {
      busy = true;
      error = null;
    });
    try {
      final commit = await action();
      if (mounted && generation == _generation) setState(commit);
    } catch (failure) {
      if (mounted && generation == _generation) {
        if (locked) widget.storage.invokeMethod<void>('lock').ignore();
        if (failure is! PlatformException || failure.code != 'cancelled') {
          setState(
            () => error =
                failure is PlatformException && failure.code == 'not_enrolled'
                ? 'Set up a fingerprint or another strong biometric in Android Settings, then try again.'
                : 'Cannot open protected storage. Check your biometric settings or try again.',
          );
        }
      }
    } finally {
      if (mounted && generation == _generation) setState(() => busy = false);
    }
  }

  @override
  Widget build(BuildContext context) => widget.builder(context, this);
}

class Locked extends StatelessWidget {
  const Locked({required this.access, super.key});
  final Access access;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final setup = !access.locked;
    return Scaffold(
      body: SafeArea(
        child: Center(
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(28),
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 390),
              child: Column(
                children: [
                  const Dragon(busy: false, size: 232),
                  const SizedBox(height: 32),
                  Text(
                    'Hoardling Private',
                    style: text.headlineSmall?.copyWith(
                      color: Hoard.butter,
                      fontSize: 36,
                      letterSpacing: -1.3,
                    ),
                  ),
                  const SizedBox(height: 12),
                  Text(
                    access.error ??
                        (setup
                            ? 'Your last balance and activity stay encrypted on this phone. Leaving locks the app, with 30 seconds to switch apps during sign-in.'
                            : access.pausedSignIn
                            ? 'Unlock to continue your sign-in.'
                            : 'Unlock to see saved activity without contacting your bank.'),
                    textAlign: TextAlign.center,
                    style: text.bodyLarge?.copyWith(
                      color: Hoard.of(context).mist,
                    ),
                  ),
                  const SizedBox(height: 24),
                  FilledButton.icon(
                    icon: const Icon(Icons.fingerprint_rounded, size: 26),
                    style: FilledButton.styleFrom(
                      backgroundColor: Hoard.gold,
                      foregroundColor: Hoard.ink,
                      minimumSize: const Size(302, 56),
                    ),
                    onPressed: access.busy
                        ? null
                        : setup
                        ? access.enable
                        : access.unlock,
                    label: Text(
                      setup
                          ? 'Protect with biometrics'
                          : 'Unlock with biometrics',
                    ),
                  ),
                  if (access.pausedSignIn)
                    TextButton(
                      style: TextButton.styleFrom(
                        foregroundColor: Hoard.butter,
                      ),
                      onPressed: access.busy ? null : access.lock,
                      child: const Text('Cancel sign-in'),
                    )
                  else if (!setup)
                    TextButton(
                      style: TextButton.styleFrom(
                        foregroundColor: Hoard.butter,
                      ),
                      onPressed: access.busy ? null : () => _confirm(context),
                      child: const Text('Delete saved data'),
                    ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }

  Future<void> _confirm(BuildContext context) async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Delete saved data?'),
        content: const Text(
          'This removes the encrypted reading from this phone. You will need to set up biometrics and sign in again.',
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context),
            child: const Text('Cancel'),
          ),
          TextButton(
            onPressed: () => Navigator.pop(context, true),
            child: const Text('Delete'),
          ),
        ],
      ),
    );
    if (confirmed == true && context.mounted) await access.erase();
  }
}
