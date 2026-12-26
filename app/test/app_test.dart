import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:hoardling/main.dart';
import 'package:hoardling/src/dragon.dart';
import 'package:hoardling/src/engine.dart';
import 'package:hoardling/src/model.dart';

final today = DateUtils.dateOnly(DateTime.now());

Reading reading({
  int balance = 123456,
  bool cardsOnly = false,
  List<Transaction>? rows,
}) => Reading(
  receivedAt: today.add(const Duration(hours: 9, minutes: 5)),
  currency: 'EUR',
  minorDigits: 2,
  balanceMinor: balance,
  cardsAndAtmsOnly: cardsOnly,
  transactions:
      rows ??
      [
        Transaction(
          amountMinor: -420,
          label: 'Bakery',
          paid: today,
          booked: today.subtract(const Duration(days: 1)),
          accounted: today,
          valued: today,
        ),
        Transaction(amountMinor: -100, label: 'Bakery', paid: today),
        const Transaction(amountMinor: 5000, label: 'Refund'),
      ],
);

class FakeEngine implements Engine {
  final connected = <String>[];
  final replies = <Object>[];
  DemoOutcome? outcome;
  Completer<void>? gate;
  Problem? listing;

  @override
  Future<List<AccountChoice>> accounts() async {
    if (listing case final problem?) throw problem;
    return const [
      AccountChoice(id: 'a', name: 'Everyday'),
      AccountChoice(id: 'b', name: 'Savings'),
    ];
  }

  @override
  Future<void> connect(String id) async => connected.add(id);

  @override
  Future<void> disconnect(String id) async => connected.remove(id);

  @override
  Future<Reading> refresh(String id) async {
    await gate?.future;
    if (id == 'b') return reading(balance: 900, rows: const []);
    final reply = replies.isEmpty ? reading() : replies.removeAt(0);
    if (reply is Reading) return reply;
    throw reply;
  }

  @override
  Future<void> setNextDemoRefresh(DemoOutcome next) async => outcome = next;
}

void main() {
  late FakeEngine engine;
  setUp(() => engine = FakeEngine());

  Future<void> open(WidgetTester tester) async {
    await tester.pumpWidget(HoardlingApp(engine: engine));
    await tester.pumpAndSettle();
  }

  testWidgets('shows balance, receipt time and grouped history', (
    tester,
  ) async {
    await open(tester);
    expect(find.text('€1,234.56'), findsOneWidget);
    expect(find.text('Read today at 09:05'), findsOneWidget);
    expect(find.text('Today'), findsOneWidget);
    expect(find.text('Bakery'), findsNWidgets(2));
    expect(find.text('\u2212€4.20'), findsOneWidget);
    expect(find.text('No date given'), findsOneWidget);
    expect(find.text('+€50.00'), findsOneWidget);
    expect(find.textContaining('Older payments may exist'), findsOneWidget);
  });

  testWidgets('says when history covers cards and cash only', (tester) async {
    engine.replies.add(reading(cardsOnly: true));
    await open(tester);
    expect(find.textContaining('cash withdrawals only'), findsOneWidget);
  });

  testWidgets('a failed refresh keeps the old reading and its time', (
    tester,
  ) async {
    await open(tester);
    engine.replies.add(const Problem(ProblemKind.unavailable, 'Bank down.'));
    await tester.tap(find.text('Refresh'));
    await tester.pumpAndSettle();
    expect(find.text('€1,234.56'), findsOneWidget);
    expect(
      find.text('Bank down. This is what we read today at 09:05.'),
      findsOneWidget,
    );
    expect(find.text('Refresh'), findsOneWidget);
    expect(engine.connected, ['a', 'b']);
  });

  testWidgets('an expired session waits for an explicit sign-in', (
    tester,
  ) async {
    await open(tester);
    engine.replies.add(
      const Problem(ProblemKind.signInRequired, 'Sign in again to refresh.'),
    );
    await tester.tap(find.text('Refresh'));
    await tester.pumpAndSettle();
    expect(engine.connected, ['a', 'b']);
    expect(find.text('€1,234.56'), findsOneWidget);

    await tester.drag(
      find.byType(CustomScrollView).first,
      const Offset(0, 400),
    );
    await tester.pumpAndSettle();
    expect(engine.connected, ['a', 'b']);
    expect(find.text('Sign in again'), findsOneWidget);

    engine.replies.add(reading(balance: 100));
    await tester.tap(find.text('Sign in again'));
    await tester.pumpAndSettle();
    expect(engine.connected, ['a', 'b', 'a']);
    expect(find.text('€1.00'), findsOneWidget);
  });

  testWidgets('a first read that fails shows no balance', (tester) async {
    engine.replies.add(StateError('synthetic'));
    await open(tester);
    expect(find.text('Hoardling could not read this account.'), findsOneWidget);
    expect(find.textContaining('€'), findsNothing);
    expect(find.text('Sign in again'), findsOneWidget);
  });

  testWidgets('refreshing blocks a second request and moves the dragon', (
    tester,
  ) async {
    await open(tester);
    engine.gate = Completer();
    await tester.tap(find.text('Refresh'));
    await tester.pump();
    expect(find.text('Refreshing'), findsOneWidget);
    expect(tester.hasRunningAnimations, isTrue);
    engine.gate!.complete();
    await tester.pumpAndSettle();
    expect(find.text('Refresh'), findsOneWidget);
  });

  testWidgets('reduced motion keeps the dragon still and jumps pages', (
    tester,
  ) async {
    tester.platformDispatcher.accessibilityFeaturesTestValue =
        const FakeAccessibilityFeatures(disableAnimations: true);
    addTearDown(tester.platformDispatcher.clearAccessibilityFeaturesTestValue);
    await tester.pumpWidget(
      MaterialApp(
        builder: (context, child) => MediaQuery(
          data: MediaQuery.of(context).copyWith(disableAnimations: true),
          child: child!,
        ),
        home: const Dragon(busy: true),
      ),
    );
    await tester.pumpAndSettle();
    await open(tester);
    await tester.tap(find.text('Savings'));
    await tester.pumpAndSettle();
    expect(find.text('€9.00'), findsOneWidget);
  });

  testWidgets('switching accounts shows an empty history', (tester) async {
    await open(tester);
    await tester.tap(find.text('Savings'));
    await tester.pumpAndSettle();
    expect(find.text('€9.00'), findsOneWidget);
    expect(
      find.text('The bank returned no payments for this account.'),
      findsOneWidget,
    );
  });

  testWidgets('a payment opens the dates the bank supplied', (tester) async {
    await open(tester);
    await tester.tap(find.text('Bakery').first);
    await tester.pumpAndSettle();
    for (final name in [
      'Paid',
      'Booked by the bank',
      'Accounting date',
      'Value date',
    ]) {
      expect(find.text(name), findsOneWidget);
    }
    expect(find.text('Yesterday'), findsOneWidget);
  });

  testWidgets('the demo sheet picks the next refresh', (tester) async {
    await open(tester);
    await tester.tap(find.text('Demo data'));
    await tester.pumpAndSettle();
    engine.replies.add(const Problem(ProblemKind.unavailable, 'Bank down.'));
    await tester.tap(find.text('When the bank is down'));
    await tester.pumpAndSettle();
    expect(engine.outcome, DemoOutcome.unavailable);
    expect(find.textContaining('Bank down.'), findsOneWidget);
  });

  testWidgets('a failed account list is reported', (tester) async {
    engine.listing = const Problem(ProblemKind.stopped, 'Unknown request.');
    await open(tester);
    expect(find.text('Unknown request.'), findsOneWidget);
  });

  testWidgets('large text fits a small phone in both themes', (tester) async {
    tester.view.physicalSize = const Size(320, 568);
    tester.view.devicePixelRatio = 1;
    tester.platformDispatcher.textScaleFactorTestValue = 2;
    addTearDown(tester.view.reset);
    addTearDown(tester.platformDispatcher.clearAllTestValues);
    for (final brightness in Brightness.values) {
      engine.replies.add(
        reading(
          balance: -123456789012,
          rows: [
            Transaction(
              amountMinor: -12345678,
              label: 'A merchant with a very long name',
              paid: DateTime(today.year, 9, 30),
              booked: DateTime(today.year, 9, 30),
            ),
          ],
        ),
      );
      tester.platformDispatcher.platformBrightnessTestValue = brightness;
      await open(tester);
      await tester.tap(find.text('Demo data'));
      await tester.pumpAndSettle();
      Navigator.pop(tester.element(find.text('When the bank answers')));
      await tester.pumpAndSettle();
      await expectLater(tester, meetsGuideline(textContrastGuideline));
      await expectLater(tester, meetsGuideline(androidTapTargetGuideline));
      final row = find.textContaining('A merchant');
      await tester.scrollUntilVisible(
        row,
        100,
        scrollable: find
            .descendant(
              of: find.byType(CustomScrollView).first,
              matching: find.byType(Scrollable),
            )
            .first,
      );
      await tester.ensureVisible(row);
      await tester.pumpAndSettle();
      await tester.tap(row);
      await tester.pumpAndSettle();
      expect(find.text('Booked by the bank'), findsOneWidget);
      await tester.pumpWidget(const SizedBox());
    }
  });
}
