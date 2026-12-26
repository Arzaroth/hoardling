import 'package:flutter/foundation.dart';

import 'engine.dart';
import 'model.dart';

class Account extends ChangeNotifier {
  Account(this._engine, this.choice, {this.reading, this.onRead})
    : restored = reading != null;

  final void Function(String, Reading)? onRead;
  bool restored;

  final Reader _engine;
  bool get personal => _engine is FortuneoReader;
  bool _connected = false;
  bool get needsSignIn =>
      (personal && !_connected) || (problem?.needsConnection ?? false);
  final AccountChoice choice;

  Reading? reading;
  Problem? problem;
  bool busy = false;
  bool _disposed = false;

  Future<void> connect() => _run(() async {
    if (personal) {
      restored = reading != null;
    } else if (!restored) {
      reading = null;
    }
    await _engine.connect(choice.id);
    if (!_disposed) {
      _connected = true;
      await _read();
    }
  });

  Future<void> refresh() => restored && !personal ? connect() : _run(_read);

  Future<void> _read() async {
    final update = await _engine.refresh(choice.id);
    if (_disposed) return;
    reading = update;
    restored = false;
    onRead?.call(choice.id, update);
  }

  Future<void> _run(Future<void> Function() work) async {
    if (busy || _disposed) return;
    busy = true;
    problem = null;
    notifyListeners();
    try {
      await work();
    } on Problem catch (error) {
      if (error.needsConnection) _connected = false;
      problem = error;
    } catch (_) {
      _connected = false;
      problem = const Problem(ProblemKind.stopped, _unexpected);
    }
    busy = false;
    if (!_disposed) notifyListeners();
  }

  @override
  void dispose() {
    _disposed = true;
    _engine.disconnect(choice.id).ignore();
    super.dispose();
  }
}

const _unexpected = 'Hoardling could not read this account.';
