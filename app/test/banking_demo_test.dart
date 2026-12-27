import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:hoardling/src/actions/workspace.dart';
import 'package:hoardling/src/theme.dart';

void main() {
  Future<void> start(WidgetTester t) async {
    t.view.physicalSize = const Size(390, 844);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.resetPhysicalSize);
    addTearDown(t.view.resetDevicePixelRatio);
    await t.pumpWidget(
      MaterialApp(
        theme: light,
        home: Builder(
          builder: (context) => Scaffold(
            body: TextButton(
              onPressed: () => openDemoBank(context),
              child: const Text('Demo'),
            ),
          ),
        ),
      ),
    );
    await tap(t, 'Demo');
  }

  testWidgets(
    'review returns to the same draft, changes account, handles no reply and resets on exit',
    (t) async {
      await start(t);
      await tap(t, 'New transfer');
      await tap(t, 'Review');
      expect(find.text('Select an active beneficiary.'), findsOneWidget);
      await tap(t, 'Beneficiary');
      await tap(t, 'River Demo');
      await t.enterText(find.byType(TextFormField).first, '10,55');
      await t.enterText(find.byType(TextFormField).last, 'Coffee');
      await tap(t, 'Review');
      expect(find.textContaining('Coffee'), findsWidgets);
      await tap(t, 'Back');
      await tap(t, 'Everyday · €2,450.30');
      await tap(t, 'Joint · €850.00');
      await tap(t, 'Review');
      expect(find.textContaining('Joint → River'), findsOneWidget);
      await tap(t, 'Accept');
      await tap(t, 'Lose reply');
      await tap(t, 'Approve demo');
      expect(find.text('New transfer'), findsNothing);
      await tap(t, 'Check status');
      expect(find.text('€839.45'), findsOneWidget);
      await t.tap(find.byTooltip('Dismiss'));
      await t.pumpAndSettle();
      await t.pageBack();
      await t.pumpAndSettle();
      await tap(t, 'Demo');
      expect(find.text('€850.00'), findsOneWidget);
    },
  );

  testWidgets(
    'beneficiary directory, editing, pending activation, refusal and removal',
    (t) async {
      await start(t);
      await tap(t, 'People');
      await tap(t, 'Add beneficiary');
      await tap(t, 'Review');
      expect(find.text('Choose a beneficiary.'), findsOneWidget);
      await tap(t, 'Cedar Demo');
      await approve(t);
      expect(find.textContaining('Active on'), findsOneWidget);
      await tap(t, 'Next day');
      expect(find.textContaining('Active on'), findsNothing);
      await tap(t, 'Edit');
      await tap(t, 'Lake Demo');
      await approve(t);
      expect(find.text('Lake Demo'), findsOneWidget);
      await press(t, find.text('Remove').last);
      await tap(t, 'Accept');
      await tap(t, 'Decline');
      await tap(t, 'Approve demo');
      expect(find.textContaining('Declined'), findsOneWidget);
      await press(t, find.text('Remove').last);
      await tap(t, 'Approve demo');
      expect(find.text('Lake Demo'), findsNothing);
    },
  );

  testWidgets(
    'date picker, recurring order, linked recipient protection, edit, skip and cancel',
    (t) async {
      await start(t);
      await tap(t, 'Scheduled');
      await tap(t, 'Schedule transfer');
      await tap(t, 'Beneficiary');
      await tap(t, 'River Demo');
      await t.enterText(find.byType(TextFormField).first, '12');
      await tap(t, 'Once');
      await tap(t, 'Monthly');
      await tap(t, 'End date (optional)');
      await tap(t, 'OK');
      await tap(t, 'No end date');
      await press(t, find.textContaining('First date'));
      await tap(t, 'OK');
      await approve(t);
      expect(find.text('Monthly · €12.00'), findsOneWidget);
      await tap(t, 'People');
      await tap(t, 'Remove');
      expect(find.textContaining('linked transfers'), findsOneWidget);
      await tap(t, 'Scheduled');
      await tap(t, 'Edit');
      await t.enterText(find.byType(TextFormField).first, '10');
      await approve(t);
      expect(find.text('Monthly · €10.00'), findsOneWidget);
      await tap(t, 'Skip next');
      await tap(t, 'Approve demo');
      await tap(t, 'Cancel series');
      await tap(t, 'Approve demo');
      expect(find.text('No scheduled transfers.'), findsOneWidget);
    },
  );

  testWidgets(
    'card controls, single use card, hide on inactive and revocation',
    (t) async {
      await start(t);
      await tap(t, 'Cards');
      await tap(t, 'Settings');
      await tap(t, 'Temporary lock');
      await tap(t, 'Online payments');
      await t.enterText(find.byType(TextFormField), '55.22');
      await approve(t);
      expect(find.text('New virtual card'), findsNothing);
      await tap(t, 'Settings');
      await tap(t, 'Temporary lock');
      await tap(t, 'Online payments');
      await approve(t);
      await tap(t, 'New virtual card');
      await t.enterText(find.byType(TextFormField), '42');
      await tap(t, '7 days');
      await tap(t, '1 day');
      await approve(t);
      await tap(t, 'Reveal');
      expect(find.textContaining('DEMO-ONLY'), findsOneWidget);
      t.binding.handleAppLifecycleStateChanged(AppLifecycleState.inactive);
      await t.pumpAndSettle();
      expect(find.textContaining('DEMO-ONLY'), findsNothing);
      t.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
      await t.pumpAndSettle();
      await tap(t, 'Revoke');
      await tap(t, 'Approve demo');
      expect(find.text('Reveal'), findsNothing);
    },
  );

  testWidgets('background invalidates approval without accepting a change', (
    t,
  ) async {
    await start(t);
    await tap(t, 'People');
    await tap(t, 'Remove');
    t.binding.handleAppLifecycleStateChanged(AppLifecycleState.inactive);
    t.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
    await t.pumpAndSettle();
    await tap(t, 'Approve demo');
    expect(find.textContaining('Review expired'), findsOneWidget);
    expect(find.text('River Demo'), findsOneWidget);
  });
}

Future<void> press(WidgetTester t, Finder finder) async {
  await t.ensureVisible(finder.first);
  await t.pumpAndSettle();
  await t.tap(finder.first);
  await t.pumpAndSettle();
}

Future<void> tap(WidgetTester t, String text) => press(t, find.text(text));

Future<void> approve(WidgetTester t) async {
  await tap(t, 'Review');
  await tap(t, 'Approve demo');
}
