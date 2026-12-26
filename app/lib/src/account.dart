import 'package:flutter/foundation.dart';

import 'engine.dart';
import 'model.dart';

class Account extends ChangeNotifier {
  Account(this._engine, this.choice, {this.reading, this.onRead})
    : restored = reading != null;

  final void Function(String, Reading)? onRead;
  bool restored;

  final Engine _engine;
  final AccountChoice choice;

  Reading? reading;
  Problem? problem;
  bool busy = false;
  bool _disposed = false;

  Future<void> connect() => _run(() async {
    if (!restored) reading = null;
    await _engine.connect(choice.id);
    if (!_disposed) await _read();
  });

  Future<void> refresh() => restored ? connect() : _run(_read);

  Future<void> _read() async {
    final update = await _engine.refresh(choice.id);
    if (_disposed) return;
    reading = update;
    restored = false;
    onRead?.call(choice.id, update);
  }

  Future<void> _run(Future<void> Function() work) async {
    if (busy) return;
    busy = true;
    problem = null;
    notifyListeners();
    try {
      await work();
    } on Problem catch (error) {
      problem = error;
    } catch (_) {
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
