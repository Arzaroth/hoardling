import 'dart:async';
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:hoardling/main.dart';
import 'package:hoardling/src/model.dart';

import 'app_test.dart' show FakeEngine, reading;

void main() {
  const channel = MethodChannel('hoardling/snapshots');
  late FakeEngine engine;
  Uint8List? saved;
  String? fail;
  Completer<void>? prompt;
  final calls = <String>[];

  setUp(() {
    saved = null;
    fail = null;
    prompt = null;
    calls.clear();
    engine = FakeEngine();
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
        .setMockMethodCallHandler(channel, (call) async {
          calls.add(call.method);
          if (fail == call.method) throw PlatformException(code: 'unavailable');
          switch (call.method) {
            case 'requiresUnlock':
              return saved != null;
            case 'enable':
            case 'save':
              saved = call.arguments as Uint8List;
            case 'unlock':
              await prompt?.future;
              return saved;
            case 'erase':
              saved = null;
          }
          return null;
        });
  });

  Future<void> tap(WidgetTester tester, String label) async {
    await tester.tap(find.text(label));
    await tester.pumpAndSettle();
  }

  Future<void> open(WidgetTester tester) async {
    await tester.pumpWidget(HoardlingApp(engine: engine, storage: channel));
    await tester.pumpAndSettle();
  }

  Future<void> enable(WidgetTester tester) async {
    await open(tester);
    await tap(tester, 'Demo data');
    await tap(tester, 'Protect with biometrics');
  }

  Future<void> leave(WidgetTester tester) async {
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.paused);
    await tester.pump();
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
    await tester.pumpAndSettle();
  }

  testWidgets(
    'a restart requires biometrics, then restores without signing in',
    (tester) async {
      await enable(tester);
      expect(calls, contains('enable'));
      await tester.pumpWidget(const SizedBox());
      expect(engine.connected, isEmpty);
      await open(tester);
      expect(find.text('Everyday'), findsNothing);
      expect(engine.connected, isEmpty);
      await tap(tester, 'Unlock with biometrics');
      expect(engine.connected, isEmpty);
      expect(find.text('Saved copy from today at 09:05'), findsOneWidget);
      expect(find.text('€1,234.56'), findsOneWidget);
      expect(find.text('Bakery'), findsNWidgets(2));
      await tap(tester, 'Savings');
      expect(find.text('€9.00'), findsOneWidget);
      await tap(tester, 'Everyday');
      final before = saved;
      engine.replies.add(const Problem(ProblemKind.unavailable, 'Bank down.'));
      await tap(tester, 'Refresh');
      expect(saved, same(before));
      expect(find.textContaining('Bank down. Saved copy'), findsOneWidget);
      engine.replies.add(reading(balance: 111));
      await tap(tester, 'Refresh');
      expect(find.text('€1.11'), findsOneWidget);
      expect(saved, isNot(same(before)));
      await tap(tester, 'Lock');
      await tap(tester, 'Unlock with biometrics');
      expect(find.text('€1.11'), findsOneWidget);
    },
  );

  testWidgets('leaving locks the entire navigator including a payment sheet', (
    tester,
  ) async {
    await enable(tester);
    await tester.tap(find.text('Bakery').first);
    await tester.pumpAndSettle();
    expect(find.text('Paid'), findsOneWidget);
    await leave(tester);
    expect(find.text('Unlock with biometrics'), findsOneWidget);
    expect(find.text('Paid'), findsNothing);
    expect(find.text('Bakery'), findsNothing);
    expect(engine.connected, isEmpty);
    expect(calls, contains('lock'));
  });

  testWidgets('a late authentication result cannot reopen a locked app', (
    tester,
  ) async {
    await enable(tester);
    await tap(tester, 'Lock');
    prompt = Completer();
    await tap(tester, 'Unlock with biometrics');
    await leave(tester);
    prompt!.complete();
    await tester.pumpAndSettle();
    expect(find.text('Unlock with biometrics'), findsOneWidget);
    expect(engine.connected, isEmpty);
  });

  testWidgets(
    'cancellation, invalid keys and damage stay locked until explicit deletion',
    (tester) async {
      saved = utf8.encode('broken');
      await open(tester);
      prompt = Completer();
      await tap(tester, 'Unlock with biometrics');
      prompt!.completeError(PlatformException(code: 'cancelled'));
      await tester.pumpAndSettle();
      expect(find.textContaining('Cannot open'), findsNothing);
      prompt = null;
      fail = 'unlock';
      await tap(tester, 'Unlock with biometrics');
      expect(find.textContaining('Cannot open'), findsOneWidget);
      fail = null;
      await tap(tester, 'Unlock with biometrics');
      expect(find.textContaining('Cannot open'), findsOneWidget);
      expect(engine.connected, isEmpty);
      await tap(tester, 'Delete saved data');
      await tap(tester, 'Cancel');
      expect(saved, isNotNull);
      await tap(tester, 'Delete saved data');
      await tap(tester, 'Delete');
      expect(saved, isNull);
      expect(find.text('Everyday'), findsOneWidget);
    },
  );

  testWidgets(
    'failed setup and writes are visible and never replace good data',
    (tester) async {
      fail = 'enable';
      await enable(tester);
      expect(find.textContaining('Cannot open'), findsOneWidget);
      expect(saved, isNull);
      fail = null;
      await tap(tester, 'Demo data');
      await tap(tester, 'Protect with biometrics');
      final before = saved;
      fail = 'save';
      await tap(tester, 'Refresh');
      expect(find.textContaining('Could not save'), findsOneWidget);
      expect(saved, same(before));
      fail = null;
      await tap(tester, 'Refresh');
      expect(find.textContaining('Could not save'), findsNothing);
    },
  );

  testWidgets('locking while a refresh finishes discards the reply', (
    tester,
  ) async {
    await enable(tester);
    final before = saved;
    engine.gate = Completer();
    await tester.tap(find.text('Refresh'));
    await tester.pump();
    await tap(tester, 'Lock');
    engine.gate!.complete();
    await tester.pumpAndSettle();
    expect(saved, same(before));
    expect(find.text('Unlock with biometrics'), findsOneWidget);
  });
}
