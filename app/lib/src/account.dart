import 'package:flutter/foundation.dart';

import 'engine.dart';
import 'model.dart';

class Account extends ChangeNotifier {
  Account(this._engine, this.choice, {this.reading, this.onRead})
    : restored = reading != null;

  final void Function(String, Reading)? onRead;
  bool restored;

  final Reader _engine;
  BankReader? get bank => _engine is BankReader ? _engine : null;
  bool get personal => bank != null;
  bool get needsSignIn =>
      (personal && bank!.signedInAt == null) ||
      (problem?.needsConnection ?? false);

  void signOut() {
    bank!.close();
    problem = null;
    restored = reading != null;
    notifyListeners();
  }

  final AccountChoice choice;

  Reading? reading;
  int _selected = 0;
  int get selected => _selected;
  Reading? get displayed =>
      _selected == 0 ? reading : reading!.others[_selected - 1];

  void select(int index) {
    _selected = index;
    notifyListeners();
  }

  Problem? problem;
  bool busy = false;
  bool _disposed = false;

  Future<T> service<T>(Future<T> Function() read) async {
    if (busy || _disposed || needsSignIn) {
      throw const Problem(
        ProblemKind.unavailable,
        'Refresh the account first.',
      );
    }
    busy = true;
    notifyListeners();
    try {
      return await read();
    } finally {
      busy = false;
      if (!_disposed) notifyListeners();
    }
  }

  Future<void> connect() => _run(() async {
    if (personal) {
      restored = reading != null;
      _selected = 0;
    } else if (!restored) {
      reading = null;
    }
    await _engine.connect(choice.id);
    if (!_disposed) {
      await _read();
    }
  });

  Future<void> refresh() => restored && !personal ? connect() : _run(_read);

  Future<void> _read() async {
    final update = await _engine.refresh(choice.id);
    if (_disposed) return;
    if (_selected > update.others.length) _selected = 0;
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
    if (bank case final reader?) {
      reader.pause();
    } else {
      _engine.disconnect(choice.id).ignore();
    }
    super.dispose();
  }
}

const _unexpected = 'Hoardling could not read this account.';
