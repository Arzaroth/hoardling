import 'dart:async';
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:hoardling/main.dart';
import 'package:hoardling/src/model.dart';

import 'app_test.dart' show FakeEngine, reading;

class _AuthorizedEngine extends FakeEngine {
  _AuthorizedEngine(this.now) : expires = now().add(const Duration(days: 30));

  final DateTime Function() now;
  final DateTime expires;
  int reads = 0;
  @override
  Future<Reading> refresh(String id) {
    if (!now().isBefore(expires)) {
      throw const Problem(ProblemKind.signInRequired, 'Session expired.');
    }
    reads++;
    return super.refresh(id);
  }
}

void main() {
  const channel = MethodChannel('hoardling/snapshots');
  late FakeEngine engine;
  Uint8List? saved;
  bool protected = false;
  String? fail;
  Completer<void>? prompt;
  final calls = <String>[];

  setUp(() {
    saved = null;
    protected = false;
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
              return protected || saved != null;
            case 'enable':
            case 'save':
              protected = true;
              saved = call.arguments as Uint8List;
            case 'unlock':
              await prompt?.future;
              return saved;
            case 'erase':
              protected = false;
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
    await tester.pumpWidget(HoardlingApp(banks: [engine], storage: channel));
    await tester.pumpAndSettle();
  }

  Future<void> enable(WidgetTester tester) async {
    await open(tester);
    await tap(tester, 'Protect with biometrics');
    if (fail != 'enable') {
      await tap(tester, 'Everyday');
      await tap(tester, 'Sign in to Everyday');
    }
  }

  Future<void> leave(WidgetTester tester) async {
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.paused);
    await tester.pump();
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
    await tester.pumpAndSettle();
  }

  testWidgets('a valid month-long session cannot unlock the app', (
    tester,
  ) async {
    final bank = _AuthorizedEngine(tester.binding.clock.now);
    engine = bank;
    await enable(tester);
    expect(bank.reads, 1);
    await leave(tester);
    await tester.pump(const Duration(days: 15));
    expect(find.text('Everyday'), findsNothing);
    fail = 'unlock';
    await tap(tester, 'Unlock with biometrics');
    expect(bank.reads, 1);
    expect(find.text('Refresh'), findsNothing);
    fail = null;
    await tap(tester, 'Unlock with biometrics');
    expect(bank.reads, 1);
    await tap(tester, 'Everyday');
    await tap(tester, 'Refresh');
    expect(bank.reads, 2);
    await leave(tester);
    expect(find.text('Unlock with biometrics'), findsOneWidget);
    await tester.pump(const Duration(days: 16));
    await tap(tester, 'Unlock with biometrics');
    await tap(tester, 'Everyday');
    expect(find.textContaining('Saved copy'), findsOneWidget);
    await tap(tester, 'Refresh');
    expect(find.text('Sign in to Everyday'), findsOneWidget);
    expect(bank.reads, 2);
  });

  testWidgets('a missing snapshot cannot turn off the app lock', (
    tester,
  ) async {
    await enable(tester);
    saved = null;
    calls.clear();
    await leave(tester);
    expect(calls, isNot(contains('requiresUnlock')));
    expect(find.text('Everyday'), findsNothing);
    await tester.pumpWidget(const SizedBox());
    await open(tester);
    expect(calls, contains('requiresUnlock'));
    expect(engine.connected, isEmpty);
    await tap(tester, 'Unlock with biometrics');
    expect(find.textContaining('Cannot open'), findsOneWidget);
    expect(engine.connected, isEmpty);
  });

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
      await tap(tester, 'Everyday');
      expect(find.text('Previous sign-in · today at 09:05'), findsOneWidget);
      expect(find.text('1\u202f234,56\u00a0€'), findsOneWidget);
      expect(find.text('Bakery'), findsNWidgets(2));
      final before = saved;
      engine.replies.add(const Problem(ProblemKind.unavailable, 'Bank down.'));
      await tap(tester, 'Sign in to Everyday');
      expect(saved, same(before));
      expect(
        find.textContaining('Bank down. Previous sign-in'),
        findsOneWidget,
      );
      engine.replies.add(reading(balance: 111));
      await tap(tester, 'Refresh');
      expect(find.text('1,11\u00a0€'), findsOneWidget);
      expect(saved, isNot(same(before)));
      await tap(tester, 'Lock');
      await tap(tester, 'Unlock with biometrics');
      await tap(tester, 'Everyday');
      expect(find.text('1,11\u00a0€'), findsOneWidget);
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
    expect(engine.connected, ['a']);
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
    expect(engine.connected, ['a']);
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
      expect(find.text('Protect with biometrics'), findsOneWidget);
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
      await tap(tester, 'Protect with biometrics');
      if (fail != 'enable') {
        await tap(tester, 'Everyday');
        await tap(tester, 'Sign in to Everyday');
      }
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
