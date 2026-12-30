import 'dart:convert';
import 'dart:ffi';
import 'dart:isolate';

import 'package:ffi/ffi.dart';

import 'model.dart';
import 'sms.dart';
import 'services.dart';

@Native<Void Function(Pointer<Utf8>)>(symbol: 'hoardling_free')
external void _free(Pointer<Utf8> reply);

abstract interface class Reader {
  Future<void> connect(String id);
  Future<Reading> refresh(String id);
  Future<void> disconnect(String id);
}

@Native<Uint64 Function()>(symbol: 'hoardling_open')
external int _open();

@Native<Void Function(Uint64, Bool)>(symbol: 'hoardling_pause')
external void _pause(int handle, bool paused);

@Native<Void Function(Uint64)>(symbol: 'hoardling_close')
external void _close(int handle);

@Native<Pointer<Utf8> Function(Uint64, Bool)>(symbol: 'hoardling_next')
external Pointer<Utf8> _next(int handle, bool refresh);

@Native<Bool Function(Uint64, Pointer<Uint8>, Size)>(symbol: 'hoardling_answer')
external bool _answer(int handle, Pointer<Uint8> input, int length);

@Native<Pointer<Utf8> Function(Uint64)>(symbol: 'hoardling_transfer_sources')
external Pointer<Utf8> _sources(int handle);

@Native<Pointer<Utf8> Function(Uint64, Uint64, Size, Size)>(
  symbol: 'hoardling_transfer_limits',
)
external Pointer<Utf8> _limits(int handle, int version, int source, int target);

@Native<Pointer<Utf8> Function(Uint64, Size)>(symbol: 'hoardling_card_status')
external Pointer<Utf8> _cardStatus(int handle, int account);

@Native<Pointer<Utf8> Function(Uint64, Uint8, Size)>(symbol: 'hoardling_report')
external Pointer<Utf8> _report(int handle, int kind, int account);

@Native<Pointer<Utf8> Function(Uint64, Pointer<Uint8>, Size)>(
  symbol: 'hoardling_action',
)
external Pointer<Utf8> _action(int handle, Pointer<Uint8> data, int length);

Pointer<Utf8> _dispatch(int handle, Json request) {
  final bytes = utf8.encode(jsonEncode(request));
  final input = malloc<Uint8>(bytes.length);
  final buffer = input.asTypedList(bytes.length);
  try {
    buffer.setAll(0, bytes);
    return _action(handle, input, bytes.length);
  } finally {
    buffer.fillRange(0, buffer.length, 0);
    bytes.fillRange(0, bytes.length, 0);
    malloc.free(input);
  }
}

class LiveClient {
  const LiveClient();

  int open() => _open();
  void pause(int handle, bool paused) => _pause(handle, paused);
  void close(int handle) => _close(handle);

  bool answer(int handle, String value) {
    final bytes = utf8.encode(value);
    final input = malloc<Uint8>(bytes.length);
    final buffer = input.asTypedList(bytes.length);
    try {
      buffer.setAll(0, bytes);
      return _answer(handle, input, bytes.length);
    } finally {
      bytes.fillRange(0, bytes.length, 0);
      buffer.fillRange(0, buffer.length, 0);
      malloc.free(input);
    }
  }

  Future<Object?> next(int handle, bool refresh) =>
      Isolate.run(() => _decode(_next(handle, refresh)));

  Future<Object?> service(int handle, ServiceQuery query) => Isolate.run(
    () => _decode(switch (query) {
      ActionQuery() => _dispatch(handle, query.request),
      DirectoryQuery() => _sources(handle),
      LimitQuery() => _limits(
        handle,
        query.version,
        query.source,
        query.target,
      ),
      ReportQuery() => _report(handle, query.kind.index, query.account),
      CardQuery() => _cardStatus(handle, query.account),
    }),
  );

  static Object? _decode(Pointer<Utf8> reply) {
    try {
      return jsonDecode(reply.toDartString());
    } finally {
      _free(reply);
    }
  }
}

enum Prompt { customer, confirm, code }

typedef SignInAnswer = ({String value, String? password, SmsFill smsFill});
typedef Ask =
    Future<SignInAnswer?> Function(Prompt prompt, {required SmsFill smsFill});

abstract interface class BankReader implements Reader {
  AccountChoice get choice;
  set ask(Ask? callback);
  DateTime? get signedInAt;
  DateTime? get lastReadAt;
  bool get usedSms;
  void pause();
  void close();
}

class FortuneoReader implements BankReader {
  @override
  AccountChoice get choice =>
      const AccountChoice(id: 'fortuneo', name: 'Fortuneo');

  FortuneoReader(this.client);
  final LiveClient client;
  @override
  Ask? ask;
  int? _handle;
  SmsFill _smsFill = SmsFill.off;
  int _revision = 0;
  bool _refreshing = false;
  @override
  DateTime? signedInAt;
  DateTime? webSessionEnd;
  @override
  DateTime? lastReadAt;
  @override
  bool usedSms = false;

  @override
  void pause() {
    if (signedInAt == null) {
      close();
      return;
    }
    _revision++;
    client.pause(_handle!, true);
  }

  void _stopSms() {
    if (_smsFill == SmsFill.off) return;
    _smsFill = SmsFill.off;
    SmsConsent.stop();
  }

  @override
  void close() {
    _revision++;
    signedInAt = null;
    webSessionEnd = null;
    lastReadAt = null;
    usedSms = false;
    _refreshing = false;
    _stopSms();
    if (_handle case final handle?) client.close(handle);
    _handle = null;
  }

  static const _cancelled = Problem(ProblemKind.stopped, 'Sign-in cancelled.');

  Future<Object?> _receive(
    int handle,
    bool refresh, [
    ServiceQuery? query,
  ]) async {
    final event = query == null
        ? await client.next(handle, refresh)
        : await client.service(handle, query);
    if (_handle != handle) throw _cancelled;
    if (event case {'error': final Map<String, Object?> error}) {
      throw Problem.fromJson(error);
    }
    return event;
  }

  @override
  Future<void> connect(String id) async {
    close();
    final handle = _handle = client.open();
    try {
      while (true) {
        final event = await _receive(handle, false);
        final minutes = switch (event) {
          {'session': {'minutes': final int value}}
              when value > 0 && value <= 1440 =>
            value,
          _ => null,
        };
        if (event == 'done' || minutes != null) {
          final now = DateTime.now();
          signedInAt = now;
          if (minutes != null) {
            webSessionEnd = now.add(Duration(minutes: minutes));
          }
          _stopSms();
          return;
        }
        final name = (event as Map<String, Object?>)['prompt'] as String;
        final prompt = Prompt.values.byName(name);
        final answer = await ask!(prompt, smsFill: _smsFill);
        if (answer == null || _handle != handle) throw _cancelled;
        if (prompt == Prompt.confirm && answer.smsFill != SmsFill.off) {
          _smsFill = answer.smsFill;
          await SmsConsent.start(_smsFill);
          if (_handle != handle) throw _cancelled;
        }
        if (prompt == Prompt.code) {
          usedSms = true;
          _stopSms();
        }
        _send(handle, answer.value);
        if (prompt == Prompt.customer) {
          final next = await _receive(handle, false);
          if (next case {'prompt': 'password'}) {
            _send(handle, answer.password!);
          } else {
            throw const Problem(
              ProblemKind.stopped,
              'Unexpected sign-in step.',
            );
          }
        }
      }
    } catch (_) {
      if (_handle == handle) close();
      rethrow;
    }
  }

  void _send(int handle, String value) {
    if (!client.answer(handle, value)) {
      throw const Problem(ProblemKind.stopped, 'Sign-in timed out.');
    }
  }

  @override
  Future<Reading> refresh(String id) => _read(null, (event) {
    final reading = Reading.fromJson(event['reading']! as Json);
    lastReadAt = reading.receivedAt;
    return reading;
  });

  Future<Json> action(Json request) =>
      _read(ActionQuery(request), (event) => event['action']! as Json);

  Future<Directory> directory() => _read(
    const DirectoryQuery(),
    (event) =>
        Directory.fromJson((event['service']! as Json)['directory']! as Json),
  );

  Future<List<TransferLimit>> limits(LimitQuery query) => _read(
    query,
    (event) => ((event['service']! as Json)['limits']! as List)
        .cast<Json>()
        .map(TransferLimit.fromJson)
        .toList(),
  );

  Future<List<ReportRow>> report(ReportKind kind, int account) => _read(
    ReportQuery(kind, account),
    (event) => ((event['service']! as Json)['report']! as List)
        .cast<Json>()
        .map(ReportRow.fromJson)
        .toList(),
  );

  Future<bool> activeCard(int account) => _read(
    CardQuery(account),
    (event) => (event['service']! as Json)['active_card']! as bool,
  );

  Future<T> _read<T>(ServiceQuery? query, T Function(Json) decode) async {
    final handle = _handle;
    if (handle == null || signedInAt == null) {
      throw const Problem(
        ProblemKind.signInRequired,
        'Sign in again to refresh.',
      );
    }
    if (_refreshing) {
      throw const Problem(
        ProblemKind.unavailable,
        'Previous refresh is still finishing.',
      );
    }
    final revision = _revision;
    _refreshing = true;
    try {
      client.pause(handle, false);
      final event = await _receive(handle, true, query) as Json;
      if (revision != _revision) {
        throw const Problem(ProblemKind.unavailable, 'Refresh cancelled.');
      }
      return decode(event);
    } catch (error) {
      if (_handle == handle && !(error is Problem && !error.needsConnection)) {
        close();
      }
      rethrow;
    } finally {
      if (_handle == handle) _refreshing = false;
    }
  }

  @override
  Future<void> disconnect(String id) async => close();
}
