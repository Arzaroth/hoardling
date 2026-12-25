import 'dart:convert';
import 'dart:ffi';
import 'dart:isolate';

import 'package:ffi/ffi.dart';

import 'model.dart';

@Native<Pointer<Utf8> Function(Pointer<Utf8>)>(symbol: 'hoardling_call')
external Pointer<Utf8> _call(Pointer<Utf8> request);

@Native<Void Function(Pointer<Utf8>)>(symbol: 'hoardling_free')
external void _free(Pointer<Utf8> reply);

enum DemoOutcome {
  works('works'),
  unavailable('unavailable'),
  signInRequired('sign_in_required');

  const DemoOutcome(this.wire);
  final String wire;
}

abstract interface class Engine {
  Future<List<AccountChoice>> accounts();
  Future<void> connect(String id);
  Future<Reading> refresh(String id);
  Future<void> disconnect(String id);
  Future<void> setNextDemoRefresh(DemoOutcome outcome);
}

class NativeEngine implements Engine {
  const NativeEngine();

  @override
  Future<List<AccountChoice>> accounts() async {
    final reply = await _request({'op': 'accounts'}) as Map<String, Object?>;
    return [
      for (final account in reply['accounts']! as List<Object?>)
        AccountChoice.fromJson(account! as Map<String, Object?>),
    ];
  }

  @override
  Future<void> connect(String id) => _request({'op': 'connect', 'id': id});

  @override
  Future<Reading> refresh(String id) async {
    final reply =
        await _request({'op': 'refresh', 'id': id}) as Map<String, Object?>;
    return Reading.fromJson(reply['reading']! as Map<String, Object?>);
  }

  @override
  Future<void> disconnect(String id) =>
      _request({'op': 'disconnect', 'id': id});

  @override
  Future<void> setNextDemoRefresh(DemoOutcome outcome) =>
      _request({'op': 'demo_next', 'outcome': outcome.wire});

  Future<Object?> _request(Map<String, String> request) async {
    final text = jsonEncode(request);
    final reply = jsonDecode(await Isolate.run(() => _exchange(text)));
    if (reply case {'error': final Map<String, Object?> error}) {
      throw Problem.fromJson(error);
    }
    return reply;
  }
}

String _exchange(String request) {
  final input = request.toNativeUtf8();
  try {
    final reply = _call(input);
    try {
      return reply.toDartString();
    } finally {
      _free(reply);
    }
  } finally {
    malloc.free(input);
  }
}
