import 'dart:convert';

import 'package:flutter/foundation.dart' show mapEquals;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'dragon.dart';
import 'model.dart';
import 'theme.dart';

class Protection extends StatefulWidget {
  const Protection({required this.storage, required this.builder, super.key});

  final MethodChannel? storage;
  final Widget Function(BuildContext, Access) builder;

  @override
  Access createState() => Access();
}

class Access extends State<Protection> with WidgetsBindingObserver {
  late bool locked = widget.storage != null;
  bool get available => widget.storage != null;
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
    if (widget.storage != null) _check();
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if ((enabled || busy) &&
        (state == AppLifecycleState.hidden ||
            state == AppLifecycleState.paused)) {
      lock();
    }
  }

  void lock() {
    _generation++;
    _readings.clear();
    setState(() {
      locked = true;
      busy = false;
      error = null;
    });
    widget.storage!.invokeMethod<void>('lock').ignore();
    if (!enabled) _check();
  }

  Future<void> _check() => _run(() async {
    final required = await widget.storage!.invokeMethod<bool>('requiresUnlock');
    return () {
      enabled = required!;
      locked = required;
    };
  });

  Uint8List get _encoded => utf8.encode(jsonEncode(_readings));

  void record(String id, Reading reading) {
    if (locked || !available) return;
    _readings[id] = reading;
    if (enabled) _save();
  }

  Future<void> _save() async {
    final generation = _generation;
    try {
      await widget.storage!.invokeMethod<void>('save', _encoded);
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
    await widget.storage!.invokeMethod<void>('enable', _encoded);
    return () {
      enabled = true;
      if (!mapEquals(initial, _readings)) _save();
    };
  });

  Future<void> unlock() => _run(() async {
    final bytes = await widget.storage!.invokeMethod<Uint8List>('unlock');
    final decoded = jsonDecode(utf8.decode(bytes!)) as Map<String, dynamic>;
    final readings = decoded.map(
      (id, value) =>
          MapEntry(id, Reading.fromJson(value as Map<String, Object?>)),
    );
    return () {
      _readings.addAll(readings);
      locked = false;
    };
  });

  Future<void> erase() => _run(() async {
    await widget.storage!.invokeMethod<void>('erase');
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
        if (locked) widget.storage!.invokeMethod<void>('lock').ignore();
        if (failure is! PlatformException || failure.code != 'cancelled') {
          setState(
            () => error =
                'Cannot open protected storage. Check your biometric settings or try again.',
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
    return Scaffold(
      body: SafeArea(
        child: Center(
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(28),
            child: Column(
              children: [
                const Dragon(busy: false),
                const SizedBox(height: 32),
                Text(
                  'Hoardling',
                  style: text.headlineSmall?.copyWith(color: Hoard.butter),
                ),
                const SizedBox(height: 12),
                Text(
                  access.error ??
                      'Unlock your saved demo accounts on this phone.',
                  textAlign: TextAlign.center,
                  style: text.bodyLarge?.copyWith(
                    color: Hoard.of(context).mist,
                  ),
                ),
                const SizedBox(height: 24),
                FilledButton(
                  style: FilledButton.styleFrom(
                    backgroundColor: Hoard.gold,
                    foregroundColor: const Color(0xff07343a),
                  ),
                  onPressed: access.busy ? null : access.unlock,
                  child: const Text('Unlock with biometrics'),
                ),
                TextButton(
                  style: TextButton.styleFrom(foregroundColor: Hoard.butter),
                  onPressed: access.busy ? null : () => _confirm(context),
                  child: const Text('Delete saved data'),
                ),
              ],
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
          'This removes the encrypted copy and turns off biometric unlock. You can start a fresh demo.',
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
