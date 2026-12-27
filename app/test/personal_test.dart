import 'dart:async';
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:hoardling/main.dart';
import 'package:hoardling/src/engine.dart';

import 'app_test.dart' show FakeEngine, reading;

class _Client implements LiveClient {
  final events = <Object>[];
  final closed = <int>[];
  final answers = <String>[];
  final requests = <bool>[];
  int starts = 0;
  bool timedOut = false;

  @override
  int open() => ++starts;

  @override
  void close(int handle) => closed.add(handle);

  @override
  bool answer(int handle, String value) {
    answers.add(value);
    return !timedOut;
  }

  @override
  Future<Object?> next(int handle, bool refresh) async {
    requests.add(refresh);
    return events.removeAt(0);
  }
}

Object result(int balance, {bool limited = false}) =>
    jsonDecode(
          jsonEncode({
            'reading': reading(balance: balance, cardsOnly: limited),
          }),
        )
        as Object;

Object error(String kind) => {
  'error': <String, Object?>{'kind': kind, 'message': 'Synthetic failure.'},
};

void main() {
  const channel = MethodChannel('hoardling/snapshots');
  const sms = MethodChannel('hoardling/sms');
  final calls = <String>[];
  late Future<String?> Function() receive;
  late _Client client;
  Uint8List? stored;
  bool enrolled = true;
  bool denyUnlock = false;

  setUp(() {
    client = _Client();
    calls.clear();
    receive = () async => null;
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
        .setMockMethodCallHandler(sms, (call) async {
          calls.add(call.method);
          if (call.method == 'read') return receive();
          return null;
        });
    stored = null;
    enrolled = true;
    denyUnlock = false;
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
        .setMockMethodCallHandler(channel, (call) async {
          switch (call.method) {
            case 'requiresUnlock':
              return stored != null;
            case 'enable':
            case 'save':
              if (!enrolled) throw PlatformException(code: 'not_enrolled');
              stored = call.arguments as Uint8List;
            case 'unlock':
              if (denyUnlock) throw PlatformException(code: 'cancelled');
              return stored;
            case 'erase':
              stored = null;
          }
          return null;
        });
  });

  Future<void> tap(WidgetTester tester, String label) async {
    await tester.tap(find.text(label));
    await tester.pumpAndSettle();
  }

  Future<void> open(WidgetTester tester) async {
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
    await tester.pumpWidget(
      HoardlingApp(
        engine: FakeEngine(),
        storage: channel,
        banks: [FortuneoReader(client)],
      ),
    );
    await tester.pumpAndSettle();
    expect(find.text('Demo data'), findsNothing);
    expect(find.text('Sign in to Fortuneo'), findsNothing);
    await tap(
      tester,
      stored == null ? 'Protect with biometrics' : 'Unlock with biometrics',
    );
    expect(find.text('Choose your bank'), findsOneWidget);
    expect(find.text('Sign in to Fortuneo'), findsNothing);
    await tap(tester, 'Fortuneo');
    expect(find.text('Sign in to Fortuneo'), findsOneWidget);
  }

  Future<void> action(WidgetTester tester, String label) async {
    await tester.tap(find.text(label));
    await tester.pump();
    await tester.pump(const Duration(milliseconds: 450));
    await tester.pump();
  }

  Future<void> leave(WidgetTester tester) async {
    for (final state in [
      AppLifecycleState.inactive,
      AppLifecycleState.hidden,
      AppLifecycleState.paused,
      AppLifecycleState.hidden,
      AppLifecycleState.inactive,
      AppLifecycleState.resumed,
    ]) {
      tester.binding.handleAppLifecycleStateChanged(state);
      await tester.pump();
    }
    await tester.pumpAndSettle();
  }

  testWidgets('enrollment is required before sign-in', (tester) async {
    enrolled = false;
    await tester.pumpWidget(
      HoardlingApp(
        engine: FakeEngine(),
        storage: channel,
        banks: [FortuneoReader(client)],
      ),
    );
    await tester.pumpAndSettle();
    await tap(tester, 'Protect with biometrics');
    expect(find.textContaining('Android Settings'), findsOneWidget);
    expect(find.text('Sign in to Fortuneo'), findsNothing);
    expect(client.starts, 0);
    expect(stored, isNull);
  });

  testWidgets(
    'explicit password and SMS, refresh, expiry, cancellation and offline restart',
    (tester) async {
      await open(tester);
      expect(client.starts, 0);
      expect(utf8.decode(stored!), '{}');
      client.events.addAll([
        {'prompt': 'customer'},
        {'prompt': 'password'},
        {'prompt': 'confirm'},
        {'prompt': 'code'},
        'done',
        result(123456, limited: true),
        error('unavailable'),
        result(999),
        error('sign_in_required'),
        {'prompt': 'confirm'},
      ]);
      await action(tester, 'Sign in to Fortuneo');
      final field = find.byType(TextField);
      expect(field, findsNWidgets(2));
      await tester.enterText(field.first, 'synthetic-id');
      await leave(tester);
      expect(client.closed, isEmpty);
      expect(client.answers, isEmpty);
      expect(field, findsNothing);
      await action(tester, 'Unlock with biometrics');
      expect(
        tester.widget<TextField>(field.first).controller!.text,
        'synthetic-id',
      );
      await tester.enterText(field.last, 'test-input-é');
      await action(tester, 'Sign in');
      expect(client.answers, ['synthetic-id', 'test-input-é']);
      expect(field, findsNothing);
      await action(tester, 'Request one SMS');
      expect(find.textContaining('recipient'), findsOneWidget);
      await leave(tester);
      expect(client.answers, ['synthetic-id', 'test-input-é', 'yes']);
      await action(tester, 'Unlock with biometrics');
      expect(field, findsNWidgets(6));
      await tester.enterText(field.first, '1x2');
      expect(
        tester
            .widget<FilledButton>(
              find.widgetWithText(FilledButton, 'Verify sign-in'),
            )
            .onPressed,
        isNull,
      );
      await tester.enterText(field.first, '012345');
      await tester.pump();
      await tap(tester, 'Verify sign-in');
      expect(client.answers, ['synthetic-id', 'test-input-é', 'yes', '012345']);
      expect(client.requests, [false, false, false, false, false, true]);
      expect(find.textContaining('Cards and cash only'), findsOneWidget);
      final saved = utf8.decode(stored!);
      expect(saved, isNot(contains('synthetic-id')));
      expect(saved, isNot(contains('test-input')));
      expect(find.text('€1,234.56'), findsOneWidget);
      await tap(tester, 'Refresh');
      expect(client.closed, isEmpty);
      expect(find.textContaining('Synthetic failure'), findsOneWidget);
      expect(utf8.decode(stored!), saved);
      await tap(tester, 'Refresh');
      expect(find.text('€9.99'), findsOneWidget);
      await tap(tester, 'Refresh');
      expect(client.closed, [1]);
      expect(client.starts, 1);
      await action(tester, 'Sign in to Fortuneo');
      await tap(tester, 'Cancel');
      expect(client.closed, [1, 2]);
      expect(client.answers, hasLength(4));
      expect(find.textContaining('Previous sign-in'), findsOneWidget);
      await tester.pumpWidget(const SizedBox());
      await open(tester);
      expect(client.starts, 2);
      expect(find.text('€9.99'), findsOneWidget);
      await tester.drag(
        find.byType(CustomScrollView).first,
        const Offset(0, 400),
      );
      await tester.pumpAndSettle();
      expect(client.starts, 2);
      await tap(tester, 'Lock');
      await tap(tester, 'Delete saved data');
      await tap(tester, 'Delete');
      expect(stored, isNull);
      expect(find.text('Protect with biometrics'), findsOneWidget);
    },
  );

  testWidgets(
    'cancelling while locked discards input and a later lock drops an in-flight reading',
    (tester) async {
      await open(tester);
      final late = Completer<Object>();
      client.events.addAll([
        {'prompt': 'customer'},
        'done',
        late.future,
      ]);
      await action(tester, 'Sign in to Fortuneo');
      await tester.enterText(find.byType(TextField).last, 'invented');
      await leave(tester);
      await tap(tester, 'Cancel sign-in');
      expect(client.closed, [1]);
      expect(client.answers, isEmpty);
      expect(find.byType(TextField), findsNothing);
      await tap(tester, 'Unlock with biometrics');
      await tap(tester, 'Fortuneo');
      await action(tester, 'Sign in to Fortuneo');
      await leave(tester);
      expect(client.closed, [1, 2]);
      late.complete(result(100));
      await tap(tester, 'Unlock with biometrics');
      expect(utf8.decode(stored!), '{}');
      expect(find.text('€1.00'), findsNothing);
    },
  );

  testWidgets(
    'a failed first read keeps the previous sign-in separate until success',
    (tester) async {
      await open(tester);
      client.events.addAll([
        'done',
        result(452),
        'done',
        error('unavailable'),
        result(198),
      ]);
      await tap(tester, 'Sign in to Fortuneo');
      await leave(tester);
      final first = utf8.decode(stored!);
      await tap(tester, 'Unlock with biometrics');
      await tap(tester, 'Fortuneo');
      await tap(tester, 'Sign in to Fortuneo');
      expect(find.textContaining('Previous sign-in'), findsOneWidget);
      expect(find.text('€4.52'), findsOneWidget);
      expect(utf8.decode(stored!), first);
      await tap(tester, 'Refresh');
      expect(client.starts, 2);
      expect(find.textContaining('Previous sign-in'), findsNothing);
      expect(find.text('€1.98'), findsOneWidget);
      expect(find.text('€4.52'), findsNothing);
      expect(utf8.decode(stored!), isNot(first));
    },
  );

  testWidgets(
    'Android autofill can deliver both fields while locked without submitting',
    (tester) async {
      await open(tester);
      client.events.addAll([
        {'prompt': 'customer'},
        {'prompt': 'password'},
        'done',
        result(102),
      ]);
      await action(tester, 'Sign in to Fortuneo');
      final fields = tester
          .widgetList<TextField>(find.byType(TextField))
          .toList();
      expect(fields.map((f) => f.autofillHints!.single), [
        AutofillHints.username,
        AutofillHints.password,
      ]);
      expect(fields.every((f) => f.obscureText), isTrue);
      final ids = tester
          .stateList<EditableTextState>(find.byType(EditableText))
          .map((f) => f.autofillId)
          .toList();
      final config = tester.testTextInput.setClientArgs!['fields'] as List;
      expect(config, hasLength(2));
      await leave(tester);
      expect(find.text('Sign in'), findsNothing);
      expect(find.text('Fortuneo · Read only'), findsNothing);
      await tester.binding.defaultBinaryMessenger.handlePlatformMessage(
        'flutter/textinput',
        const JSONMethodCodec().encodeMethodCall(
          MethodCall('TextInputClient.updateEditingStateWithTag', [
            0,
            {
              ids.first: const TextEditingValue(text: 'test-id').toJSON(),
              ids.last: const TextEditingValue(text: 'test-secret').toJSON(),
            },
          ]),
        ),
        (_) {},
      );
      await tester.pump();
      expect(client.answers, isEmpty);
      expect(utf8.decode(stored!), '{}');
      await action(tester, 'Unlock with biometrics');
      expect(fields.map((f) => f.controller!.text), ['test-id', 'test-secret']);
      expect(client.answers, isEmpty);
      await tap(tester, 'Sign in');
      expect(client.answers, ['test-id', 'test-secret']);
      expect(client.starts, 1);
      expect(find.text('€1.02'), findsOneWidget);
    },
  );

  testWidgets(
    'declining biometrics hides the draft and the previous account until retry',
    (tester) async {
      await open(tester);
      client.events.addAll([
        'done',
        result(777),
        error('sign_in_required'),
        {'prompt': 'customer'},
      ]);
      await tap(tester, 'Sign in to Fortuneo');
      await tap(tester, 'Refresh');
      await action(tester, 'Sign in to Fortuneo');
      await tester.enterText(find.byType(TextField).last, 'test-entry');
      await leave(tester);
      denyUnlock = true;
      await tap(tester, 'Unlock with biometrics');
      expect(find.text('€7.77'), findsNothing);
      expect(find.byType(TextField), findsNothing);
      expect(find.text('Cancel sign-in'), findsOneWidget);
      expect(client.answers, isEmpty);
      expect(client.closed, [1]);
      expect(utf8.decode(stored!), isNot(contains('test-entry')));
      denyUnlock = false;
      await action(tester, 'Unlock with biometrics');
      expect(
        tester.widget<TextField>(find.byType(TextField).last).controller!.text,
        'test-entry',
      );
      await tap(tester, 'Cancel');
      expect(client.closed, [1, 2]);
      expect(find.text('€7.77'), findsOneWidget);
    },
  );

  testWidgets('paused sign-in expires without reopening or submitting', (
    tester,
  ) async {
    await open(tester);
    client.events.add({'prompt': 'customer'});
    await action(tester, 'Sign in to Fortuneo');
    await leave(tester);
    await tester.pump(const Duration(minutes: 5));
    await tester.pumpAndSettle();
    expect(client.closed, [1]);
    expect(client.answers, isEmpty);
    expect(find.text('Cancel sign-in'), findsNothing);
    await tap(tester, 'Unlock with biometrics');
    expect(find.byType(TextField), findsNothing);
    expect(client.starts, 1);
  });

  testWidgets('a different challenge cannot receive the password', (
    tester,
  ) async {
    await open(tester);
    client.events.addAll([
      {'prompt': 'customer'},
      {'prompt': 'code'},
    ]);
    await action(tester, 'Sign in to Fortuneo');
    await tester.enterText(find.byType(TextField).first, 'synthetic-id');
    await tester.enterText(find.byType(TextField).last, 'invented');
    await tap(tester, 'Sign in');
    expect(client.answers, ['synthetic-id']);
    expect(client.closed, [1]);
    expect(find.text('Unexpected sign-in step.'), findsOneWidget);
  });

  testWidgets('expired prompt does not resubmit', (tester) async {
    await open(tester);
    client.events.add({'prompt': 'customer'});
    client.timedOut = true;
    await action(tester, 'Sign in to Fortuneo');
    await tester.enterText(find.byType(TextField).first, 'synthetic-id');
    await tester.enterText(find.byType(TextField).last, 'invented');
    await tap(tester, 'Sign in');
    expect(find.text('Sign-in timed out.'), findsOneWidget);
    expect(client.closed, [1]);
  });

  test(
    'the native boundary rejects stale handles without starting a session',
    () async {
      const native = LiveClient();
      expect(native.answer(0, 'invented-é'), isFalse);
      expect(await native.next(0, false), contains('error'));
      native.close(0);
    },
  );
}
