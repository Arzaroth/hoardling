import 'package:flutter/foundation.dart';

import 'engine.dart';
import 'model.dart';

class Account extends ChangeNotifier {
  Account(this._engine, this.choice);

  final Engine _engine;
  final AccountChoice choice;

  Reading? reading;
  Problem? problem;
  bool busy = false;
  bool _disposed = false;

  Future<void> connect() => _run(() async {
    reading = null;
    await _engine.connect(choice.id);
    reading = await _engine.refresh(choice.id);
  });

  Future<void> refresh() => _run(() async {
    reading = await _engine.refresh(choice.id);
  });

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
