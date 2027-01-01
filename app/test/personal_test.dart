import 'dart:async';
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:hoardling/main.dart';
import 'package:hoardling/src/engine.dart';
import 'package:hoardling/src/model.dart';
import 'package:hoardling/src/services.dart';

import 'app_test.dart' show reading;

class _SecondBank extends FortuneoReader {
  _SecondBank(super.client);
  @override
  AccountChoice get choice =>
      const AccountChoice(id: 'second', name: 'Test Bank');
}

class _Client implements LiveClient {
  final events = <Object>[];
  final closed = <int>[];
  final pauses = <(int, bool)>[];

  @override
  void pause(int handle, bool paused) => pauses.add((handle, paused));
  final answers = <String>[];
  final requests = <bool>[];
  final queries = <ServiceQuery>[];
  @override
  Future<Object?> service(int handle, ServiceQuery query) async {
    queries.add(query);
    return events.removeAt(0);
  }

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
  final storageCalls = <String>[];
  late Future<bool> Function() resume;

  setUp(() {
    client = _Client();
    calls.clear();
    storageCalls.clear();
    resume = () async => false;
    receive = () async => null;
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
        .setMockMethodCallHandler(sms, (call) async {
          if (call.method == 'automaticEnabled') return 'disabled';
          calls.add(call.method);
          if (call.method == 'read') return receive();
          return null;
        });
    stored = null;
    enrolled = true;
    denyUnlock = false;
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
        .setMockMethodCallHandler(channel, (call) async {
          storageCalls.add(
            call.method == 'input' ? 'input:${call.arguments}' : call.method,
          );
          switch (call.method) {
            case 'resumeInput':
              return resume();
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
    if (find.text(label).hitTestable().evaluate().isEmpty) {
      await tester.ensureVisible(find.text(label));
      await tester.pump();
    }
    await tester.tap(find.text(label));
    await tester.pumpAndSettle();
  }

  Future<void> open(WidgetTester tester) async {
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
    await tester.pumpWidget(
      HoardlingApp(storage: channel, banks: [FortuneoReader(client)]),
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
    await tester.pump(const Duration(milliseconds: 450));
    await tester.pump();
  }

  Future<void> services(WidgetTester tester) async {
    await open(tester);
    expect(find.text('Transfers'), findsOneWidget);
    client.events.addAll(['done', result(500)]);
    await tap(tester, 'Sign in to Fortuneo');
    expect(client.queries, isEmpty);
  }

  Object service(Json body) => {'service': body};

  Object choices({bool multiple = false}) => service({
    'directory': {
      'version': 8,
      'sources': [
        if (multiple) {'label': 'Joint', 'recipients': []},
        {
          'label': 'Everyday',
          'recipients': [
            {'label': 'Other account', 'bank': null, 'can_check_limits': true},
            {'label': 'River', 'bank': 'Test bank', 'can_check_limits': true},
          ],
        },
      ],
    },
  });

  const load = 'Transfers';
  const reload = 'Reload beneficiaries';

  testWidgets(
    'native beneficiary and limit reads have no payment, browser or snapshot side effects',
    (tester) async {
      tester.view.physicalSize = const Size(390, 900);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.resetDevicePixelRatio);
      addTearDown(tester.view.resetPhysicalSize);
      await services(tester);
      final original = stored;
      client.events.addAll([
        service({'active_card': true}),
        choices(multiple: true),
        service({
          'limits': [
            {
              'kind': 'standard',
              'maximum': 1200,
              'minimum': 100,
              'inactive': false,
            },
            {'kind': 'instant', 'maximum': 0, 'inactive': false},
            {'kind': 'scheduled', 'maximum': 0, 'inactive': true},
          ],
        }),
        service({'limits': []}),
        choices(),
        service({
          'directory': {'version': 9, 'sources': []},
        }),
      ]);
      await tap(tester, 'Cards');
      expect(find.text('Active card on file'), findsOneWidget);
      expect((client.queries.single as CardQuery).account, 0);
      await tester.pageBack();
      await tester.pumpAndSettle();
      await tap(tester, load);
      await tap(tester, 'Debit account');
      await tap(tester, 'Joint');
      expect(find.text('No recipients for this account.'), findsOneWidget);
      await tap(tester, 'Joint');
      await tester.tap(find.text('Everyday').last);
      await tester.pumpAndSettle();
      await tester.enterText(find.byType(TextField), 'nobody');
      await tester.pumpAndSettle();
      expect(find.text('No matching recipient.'), findsOneWidget);
      await tester.enterText(find.byType(TextField), 'rIv');
      await tester.pumpAndSettle();
      await tap(tester, 'River · Test bank');
      final q = client.queries.last as LimitQuery;
      expect((q.version, q.source, q.target), (8, 1, 1));
      expect(find.text('Beneficiary not active'), findsOneWidget);
      expect(find.text('Unavailable'), findsOneWidget);
      for (final (input, message) in [
        ('0.001', 'Enter a positive amount with up to two decimals.'),
        ('0,50', 'Below minimum'),
        ('12.00', 'Within reported limits'),
        ('13', 'Above maximum'),
      ]) {
        await tester.enterText(find.byType(TextField), input);
        await tester.pumpAndSettle();
        expect(find.text(message), findsOneWidget);
      }
      expect(client.queries, hasLength(3));
      await tap(tester, 'Change');
      await tap(tester, 'Other account');
      expect(find.textContaining('no supported limits'), findsOneWidget);
      await tap(tester, reload);
      expect(find.text('Find a recipient'), findsOneWidget);
      await tap(tester, reload);
      expect(find.textContaining('no transfer accounts'), findsOneWidget);
      expect(stored, same(original));
      expect(client.requests, [false, true]);
      expect(calls, isEmpty);
      await leave(tester);
      expect(find.text('Unlock with biometrics'), findsOneWidget);
      await tap(tester, 'Unlock with biometrics');
      await tap(tester, 'Fortuneo');

      expect(find.text(load), findsOneWidget);
      expect(find.text('Active card on file'), findsNothing);
    },
  );

  testWidgets(
    'native services stop on bank refusal and keep the last balance',
    (tester) async {
      await services(tester);
      client.events.addAll([error('unavailable'), error('sign_in_required')]);
      await tap(tester, load);
      expect(find.text('Synthetic failure.'), findsOneWidget);
      await tap(tester, 'Retry');
      expect(find.textContaining('Return to the account'), findsOneWidget);
      await tester.pageBack();
      await tester.pumpAndSettle();
      expect(find.text('Sign in to Fortuneo'), findsOneWidget);
      expect(find.text('5,00\u00a0€'), findsOneWidget);
      expect(client.closed, [1]);
    },
  );

  testWidgets('cards explains sign-in and shows progress, failure and retry', (
    tester,
  ) async {
    await open(tester);
    expect(find.text('Read only'), findsNothing);
    await tap(tester, 'Cards');
    expect(find.textContaining('Return to the account'), findsOneWidget);
    expect(client.queries, isEmpty);
    await tester.pageBack();
    await tester.pumpAndSettle();
    final pending = Completer<Object>();
    client.events.addAll([
      'done',
      result(400),
      pending.future,
      service({'active_card': false}),
      service({'active_card': true}),
    ]);
    await tap(tester, 'Sign in to Fortuneo');
    await action(tester, 'Cards');
    expect(find.text('Checking card status…'), findsOneWidget);
    pending.complete(error('unavailable'));
    await tester.pumpAndSettle();
    expect(find.text('Synthetic failure.'), findsOneWidget);
    await tap(tester, 'Retry');
    expect(find.text('No active card on file'), findsOneWidget);
    await tap(tester, 'Refresh card status');
    expect(find.text('No active card on file'), findsNothing);
    expect(find.text('Active card on file'), findsOneWidget);
    expect(client.queries, hasLength(3));
  });

  testWidgets(
    'beneficiaries preserves real labels when limits cannot be checked',
    (tester) async {
      await services(tester);
      client.events.add(
        service({
          'directory': {
            'version': 4,
            'partial': true,
            'sources': [
              {
                'label': 'Source',
                'recipients': [
                  {'label': 'Recipient A', 'can_check_limits': false},
                ],
              },
            ],
          },
        }),
      );
      await tap(tester, 'Beneficiaries');
      expect(find.textContaining('list may be incomplete'), findsOneWidget);
      expect(find.text('Limits unavailable'), findsOneWidget);
      await tap(tester, 'Recipient A');
      expect(client.queries.single, isA<DirectoryQuery>());
    },
  );

  testWidgets(
    'live bank references are searchable and card notices stay out of storage',
    (tester) async {
      await open(tester);
      final data = result(500) as Json;
      final reading = data['reading']! as Json;
      final entries = reading['transactions']! as List;
      final row = entries.cast<Json>().firstWhere(
        (v) => v['label'] == 'Refund',
      );
      row['original_label'] = 'ORIGINAL 123';
      row['simplified_label'] = 'Merchant credit';
      row['card_warning'] = ['Bank message', 'Credit subject to confirmation'];
      client.events.addAll(['done', data]);
      await tap(tester, 'Sign in to Fortuneo');
      await tester.tap(find.byTooltip('Search activity'));
      await tester.pumpAndSettle();
      for (final search in ['merchant', 'original 123']) {
        await tester.enterText(find.byType(TextField), search);
        await tester.pumpAndSettle();
        expect(find.text('Refund'), findsOneWidget);
        expect(find.text('Bakery'), findsNothing);
      }
      await tap(tester, 'Refund');
      for (final label in [
        'ORIGINAL 123',
        'Merchant credit',
        'Bank message',
        'Credit subject to confirmation',
      ]) {
        expect(find.text(label), findsOneWidget);
        expect(utf8.decode(stored!), isNot(contains(label)));
      }
      expect(client.queries, isEmpty);
    },
  );

  testWidgets('activity search filters locally and resets on close', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(390, 900);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await services(tester);
    await tester.tap(find.byTooltip('Search activity'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), 'bakERY');
    await tester.pumpAndSettle();
    expect(find.text('Refund'), findsNothing);
    await tester.enterText(find.byType(TextField), 'zzz');
    await tester.pumpAndSettle();
    expect(find.text('No matching payments.'), findsOneWidget);
    await tester.tap(find.byTooltip('Close search'));
    await tester.pumpAndSettle();
    expect(find.text('Bakery'), findsNWidgets(2));
    expect(client.requests, [false, true]);
  });

  testWidgets('web session estimate never ends or renews the bank session', (
    tester,
  ) async {
    await open(tester);
    client.events.addAll([
      {
        'session': {'minutes': 27},
      },
      result(500),
      result(250),
    ]);
    await tap(tester, 'Sign in to Fortuneo');
    expect(find.textContaining('Estimated session end'), findsOneWidget);
    final original = stored;
    await tester.pump(const Duration(minutes: 25, seconds: 1));
    expect(find.textContaining('sign in again soon'), findsOneWidget);
    await tester.pump(const Duration(minutes: 2));
    expect(find.textContaining('Refresh to check'), findsOneWidget);
    expect(client.requests, [false, true]);
    expect(stored, original);
    await tap(tester, 'Refresh');
    expect(client.requests, [false, true, true]);
    expect(find.text('Sign out'), findsOneWidget);
    await tap(tester, 'Sign out');
    expect(find.textContaining('Refresh to check'), findsNothing);
    expect(find.text('Sign in to Fortuneo'), findsOneWidget);
  });

  testWidgets(
    'service menu opens only the requested report and keeps it out of saved data',
    (tester) async {
      await services(tester);
      final original = stored;
      for (final (name, kind) in [
        ('My cards', ReportKind.cards),
        ('Virtual cards', ReportKind.virtualCards),
        ('Virtual card activity', ReportKind.virtualActivity),
        ('Bank alerts', ReportKind.alerts),
        ('Forecast', ReportKind.forecast),
        ('Account details', ReportKind.accounts),
        ('Message subjects', ReportKind.messages),
        ('Service requests', ReportKind.requests),
      ]) {
        await tap(tester, 'More');
        client.events.add(
          service({
            'report': [
              {
                'title': 'Synthetic label',
                'ending': '0000',
                'fields': [
                  ['Status', 'ACTIVE'],
                ],
                'amounts': [
                  ['Available', 250],
                ],
              },
            ],
          }),
        );
        await tap(tester, name);
        final query = client.queries.last as ReportQuery;
        expect((query.kind, query.account), (kind, 0));
        expect(find.textContaining('Synthetic label'), findsOneWidget);
        expect(find.text('ACTIVE'), findsOneWidget);
        expect(find.text('2,50\u00a0€'), findsOneWidget);
        client.events.add(service({'report': []}));
        await tap(tester, 'Refresh');
        expect(find.textContaining('no entries'), findsOneWidget);
        await tester.pageBack();
        await tester.pumpAndSettle();
      }
      expect(stored, same(original));
    },
  );
  testWidgets('open virtual cards from Cards and find recipient status', (
    tester,
  ) async {
    await services(tester);
    client.events.addAll([
      service({'active_card': true}),
      service({'report': []}),
      service({
        'directory': {
          'version': 9,
          'sources': [
            {
              'label': 'Test source',
              'recipients': [
                {
                  'label': 'River',
                  'ending': '0088',
                  'active': false,
                  'can_check_limits': true,
                },
              ],
            },
          ],
        },
      }),
    ]);
    await tap(tester, 'Cards');
    await tap(tester, 'Virtual cards');
    expect((client.queries.last as ReportQuery).kind, ReportKind.virtualCards);
    await tester.pageBack();
    await tester.pumpAndSettle();
    await tester.pageBack();
    await tester.pumpAndSettle();
    await tap(tester, 'Beneficiaries');
    expect(find.textContaining('0088'), findsOneWidget);
    expect(find.textContaining('Inactive'), findsOneWidget);
  });

  testWidgets(
    'beneficiary search shows activation, account balance and the bank limit notice',
    (tester) async {
      await services(tester);
      final original = stored;
      client.events.addAll([
        service({
          'directory': {
            'version': 9,
            'sources': [
              {
                'label': 'Example',
                'balance': -350,
                'recipients': [
                  {'label': 'Other', 'can_check_limits': true},
                  {
                    'label': 'River',
                    'active': false,
                    'owner': 'Test Person',
                    'nickname': 'Home',
                    'bic': 'TESTFRPP',
                    'activation': '2027-01-02T10:00:00Z',
                    'can_check_limits': true,
                  },
                ],
              },
            ],
          },
        }),
        service({
          'limits': [
            {
              'kind': 'standard',
              'inactive': true,
              'maximum': 0,
              'message': 'Activation en attente',
            },
          ],
        }),
      ]);
      await tap(tester, 'Beneficiaries');
      expect(find.text('Balance · −3,50\u00a0€'), findsOneWidget);
      for (final term in ['test person', 'HOME', 'testfrpp']) {
        await tester.enterText(find.byType(TextField), term);
        await tester.pumpAndSettle();
        expect(find.text('Other'), findsNothing);
        expect(find.textContaining('2 Jan 2027, 10:00 UTC'), findsOneWidget);
      }
      await tap(tester, 'River');
      expect((client.queries.last as LimitQuery).target, 1);
      expect(find.text('Test Person'), findsOneWidget);
      expect(find.text('TESTFRPP'), findsOneWidget);
      expect(find.text('Home'), findsOneWidget);
      expect(find.textContaining('Activation ·'), findsOneWidget);
      await tester.drag(find.byType(ListView).last, const Offset(0, -400));
      await tester.pumpAndSettle();
      expect(find.text('Activation en attente'), findsOneWidget);
      expect(find.text('New transfer'), findsNothing);
      expect(stored, same(original));
    },
  );

  Object workflow(Json value) => {'action': value};
  Object page(String edit, {int version = 1}) => workflow({
    'version': version,
    'rows': [
      {
        'title': 'Synthetic entry',
        'detail': 'Example details',
        'edit': edit,
        'unread': true,
        'block': false,
        'notify': true,
      },
    ],
  });

  testWidgets(
    'a booked payment loads bank details on demand outside saved data',
    (tester) async {
      await open(tester);
      final data = result(500) as Json;
      final reading = data['reading']! as Json;
      final entries = reading['transactions']! as List;
      final index = entries.indexWhere((v) => (v as Json)['label'] == 'Refund');
      (entries[index] as Json)['has_details'] = true;
      client.events.addAll([
        'done',
        data,
        error('unavailable'),
        workflow({
          'info': ['Sender · Example'],
        }),
      ]);
      await tap(tester, 'Sign in to Fortuneo');
      final original = stored;
      await tester.tap(find.byTooltip('Search activity'));
      await tester.pumpAndSettle();
      await tester.enterText(find.byType(TextField), 'refund');
      await tester.pumpAndSettle();
      await tap(tester, 'Refund');
      expect(client.queries, isEmpty);
      await tap(tester, 'Get payment details');
      expect(find.text('Synthetic failure.'), findsOneWidget);
      await tap(tester, 'Get payment details');
      expect(find.text('Sender · Example'), findsOneWidget);
      expect((client.queries.last as ActionQuery).request, {
        'op': 'transaction_details',
        'account': 0,
        'index': index,
        'received_at_ms': reading['received_at_ms'],
      });
      expect(stored, same(original));
      expect(utf8.decode(stored!), isNot(contains('has_details')));
    },
  );

  for (final interrupt in [false, true]) {
    testWidgets(
      'a receipt needs confirmation and a foreground picker (interrupt = $interrupt)',
      (tester) async {
        await open(tester);
        final data = result(500) as Json;
        final reading = data['reading']! as Json;
        final entries = reading['transactions']! as List;
        final row = entries.cast<Json>().firstWhere(
          (v) => v['label'] == 'Refund',
        );
        row['has_details'] = true;
        const channel = MethodChannel('hoardling/export');
        final writes = <String>[];
        final pdf = utf8.encode('%PDF-1.6 test %%EOF');
        TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
            .setMockMethodCallHandler(channel, (call) async {
              writes.add(call.method);
              expect(call.arguments, pdf);
              return null;
            });
        client.events.addAll([
          'done',
          data,
          workflow({
            'info': ['Sender · Example'],
            'receiptReview': 4,
          }),
          workflow({'ticket': 5}),
          workflow({'ticket': 6}),
          if (!interrupt) workflow({'archive': base64Encode(pdf)}),
        ]);
        await tap(tester, 'Sign in to Fortuneo');
        final original = stored;
        await tester.tap(find.byTooltip('Search activity'));
        await tester.pumpAndSettle();
        await tester.enterText(find.byType(TextField), 'refund');
        await tester.pumpAndSettle();
        await tap(tester, 'Refund');
        await tap(tester, 'Get payment details');
        final before = client.queries.length;
        await tap(tester, 'Download transfer receipt');
        await tap(tester, 'Cancel');
        expect(client.queries, hasLength(before));
        expect(writes, isEmpty);
        await tap(tester, 'Download transfer receipt');
        await action(tester, 'Request PDF');
        expect((client.queries[before] as ActionQuery).request, {
          'op': 'generate_receipt',
          'review': 4,
        });
        expect((client.queries.last as ActionQuery).request, {
          'op': 'check_receipt',
          'ticket': 5,
        });
        if (interrupt) {
          tester.binding.handleAppLifecycleStateChanged(
            AppLifecycleState.inactive,
          );
          await tester.pump();
          tester.binding.handleAppLifecycleStateChanged(
            AppLifecycleState.resumed,
          );
        }
        await tester.pump(const Duration(seconds: 2));
        await tester.pumpAndSettle();
        expect(client.queries, hasLength(before + (interrupt ? 2 : 3)));
        expect(writes, interrupt ? isEmpty : ['receipt']);
        expect(find.text('Download transfer receipt'), findsNothing);
        expect(stored, same(original));
      },
    );
  }

  testWidgets(
    'report search filters locally and keeps original purchase selections',
    (tester) async {
      await services(tester);
      final original = stored;
      final report = service({
        'report': [
          for (final (merchant, suffix, selection) in [
            ('Market', '1111', 5),
            ('Books', '2222', 13),
          ])
            {
              'title': merchant,
              'ending': suffix,
              'purchases': selection,
              'fields': [
                ['Source card', '•••• $suffix'],
              ],
              'amounts': [
                ['Amount', selection * 100],
              ],
            },
        ],
      });
      client.events.addAll([
        report,
        workflow({'rows': []}),
        report,
      ]);
      await tap(tester, 'More');
      await tap(tester, 'Virtual card activity');
      Future<void> search(String text) async {
        await tester.enterText(find.byType(TextField), text);
        await tester.pumpAndSettle();
      }

      await search('missing');
      expect(find.text('No matching entries.'), findsOneWidget);
      await tester.tap(find.byTooltip('Clear search'));
      await tester.pumpAndSettle();
      await search('marKET');
      expect(find.textContaining('Books'), findsNothing);
      await search('€13.00');
      expect(find.textContaining('Books'), findsOneWidget);
      await search('13,00 €');
      expect(find.textContaining('Books'), findsOneWidget);
      expect(find.textContaining('Market'), findsNothing);
      await search('•••• 2222');
      expect(find.textContaining('Books'), findsOneWidget);
      expect(client.queries, hasLength(1));
      await tap(tester, 'Card purchases');
      expect((client.queries.last as ActionQuery).request['selection'], 13);
      await tap(tester, 'Close');
      await tap(tester, 'Refresh');
      expect(find.textContaining('Market'), findsOneWidget);
      expect(stored, same(original));
    },
  );

  testWidgets(
    'virtual history opens purchases and shows the remaining amount',
    (tester) async {
      await services(tester);
      final original = stored;
      client.events.addAll([
        service({
          'report': [
            {
              'title': 'Store',
              'ending': '0000',
              'fields': [],
              'amounts': [
                ['Amount', 275],
              ],
              'purchases': 9,
            },
          ],
        }),
        workflow({
          'totals': {'initial': 1000, 'purchases': 394, 'remaining': 606},
          'rows': [
            {'title': 'First shop', 'detail': 'Test purchase'},
            {'title': 'Second shop', 'detail': 'Test purchase'},
          ],
        }),
        workflow({'rows': []}),
      ]);
      await tap(tester, 'More');
      await tap(tester, 'Virtual card activity');
      await tap(tester, 'Card purchases');
      expect((client.queries.last as ActionQuery).request, {
        'op': 'card_purchases',
        'selection': 9,
      });
      for (final text in [
        'First shop',
        'Second shop',
        '10,00\u00a0€',
        '3,94\u00a0€',
        '6,06\u00a0€',
        'Remaining after purchases',
      ]) {
        expect(find.text(text), findsOneWidget);
      }
      await tap(tester, 'Close');
      await tap(tester, 'Card purchases');
      expect(find.text('No purchases returned.'), findsOneWidget);
      expect(find.text('6,06\u00a0€'), findsNothing);
      expect(stored, same(original));
    },
  );

  testWidgets(
    'existing virtual card details, purchases and separate irreversible confirmation',
    (tester) async {
      await services(tester);
      final original = stored;
      final card = workflow({
        'number': '0000000000000000',
        'code': '000',
        'expiry': '2030-12-31',
        'active': true,
      });
      client.events.addAll([
        page('virtual'),
        card,
        card,
        workflow({
          'rows': [
            {'title': 'Market', 'detail': 'Test amount'},
          ],
        }),
        workflow({'version': 2, 'summary': 'Check last debit'}),
        page('virtual', version: 3),
        workflow({'version': 4, 'summary': 'Check last debit'}),
        workflow({'result': 'Deletion confirmed'}),
      ]);
      await tap(tester, 'More');
      await tap(tester, 'Manage virtual cards');
      await tap(tester, 'Synthetic entry');
      await tap(tester, 'Reveal card');
      expect(find.textContaining('CVV'), findsOneWidget);
      await tap(tester, 'Hide card');
      await tap(tester, 'Synthetic entry');
      await tap(tester, 'Reveal card');
      tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.inactive);
      await tester.pump();
      expect(find.textContaining('CVV'), findsNothing);
      tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
      await tap(tester, 'Synthetic entry');
      await tap(tester, 'Card purchases');
      expect(find.text('Market'), findsOneWidget);
      await tap(tester, 'Close');
      await tap(tester, 'Synthetic entry');
      await tap(tester, 'Delete virtual card');
      expect(find.text('Check last debit'), findsOneWidget);
      await tap(tester, 'Cancel');
      expect((client.queries.last as ActionQuery).request['op'], 'open');
      await tap(tester, 'Synthetic entry');
      await tap(tester, 'Delete virtual card');
      await tap(tester, 'Permanently delete');
      expect((client.queries.last as ActionQuery).request, {
        'op': 'confirm',
        'version': 4,
      });
      expect(find.text('Deletion confirmed'), findsOneWidget);
      expect(stored, same(original));
    },
  );
  testWidgets(
    'beneficiary edits require review and reload the directory on return',
    (tester) async {
      await services(tester);
      client.events.addAll([
        choices(),
        workflow({
          'version': 1,
          'rows': [
            {
              'title': 'Old holder',
              'detail': 'Example bank',
              'edit': 'payee',
              'owner': 'Old holder',
              'nickname': '',
            },
          ],
        }),
        workflow({'version': 2, 'summary': 'Old holder to New holder'}),
        workflow({'result': 'Update confirmed'}),
        choices(),
      ]);
      await tap(tester, 'Beneficiaries');
      await tap(tester, 'Edit beneficiaries');
      await tap(tester, 'Old holder');
      await tester.enterText(find.byType(TextField).first, 'Été');
      await tester.enterText(find.byType(TextField).last, '<Home>');
      await tester.pumpAndSettle();
      expect(
        find.text('Use A-Z, digits and simple punctuation.'),
        findsOneWidget,
      );
      expect(find.textContaining('Use letters, accents'), findsOneWidget);
      await tester.enterText(find.byType(TextField).first, 'New holder');
      await tester.enterText(find.byType(TextField).last, 'Été & cœur');
      await tester.pumpAndSettle();
      await tap(tester, 'Review');
      expect(
        (client.queries.last as ActionQuery).request['input'],
        '["New holder","Été & cœur"]',
      );
      await tap(tester, 'Confirm change');
      expect(find.text('Update confirmed'), findsOneWidget);
      await tester.pageBack();
      await tester.pumpAndSettle();
      expect(client.queries.last, isA<DirectoryQuery>());
    },
  );
  testWidgets('a card setting is bound to the reviewed switch value', (
    tester,
  ) async {
    await services(tester);
    client.events.addAll([
      workflow({
        'version': 1,
        'rows': [
          {
            'title': 'Internet blocking',
            'detail': 'Selected',
            'edit': 'control',
            'selected': true,
          },
        ],
      }),
      workflow({'version': 2, 'summary': 'Check blocking change'}),
      workflow({'result': 'Update confirmed'}),
    ]);
    await tap(tester, 'More');
    await tap(tester, 'Internet payments');
    await tap(tester, 'Internet blocking');
    await tester.tap(find.byType(Switch));
    await tester.pumpAndSettle();
    await tap(tester, 'Review');
    expect((client.queries.last as ActionQuery).request['input'], 'false');
    await tap(tester, 'Confirm change');
    expect(find.text('Update confirmed'), findsOneWidget);
  });
  testWidgets(
    'statement search uses the current account and accepts a date range',
    (tester) async {
      await services(tester);
      client.events.addAll([
        workflow({'version': 0, 'rows': []}),
        workflow({'version': 0, 'rows': []}),
      ]);
      await tap(tester, 'More');
      await tap(tester, 'Statements');
      expect((client.queries.last as ActionQuery).request['op'], 'statements');
      await tester.tap(find.byIcon(Icons.calendar_today_outlined));
      await tester.pumpAndSettle();
      await tap(tester, 'Save');
      expect(client.queries, hasLength(2));
    },
  );

  bool pending = false;
  void journal({bool unresolved = false}) {
    pending = unresolved;
    const channel = MethodChannel('hoardling/operation');
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
        .setMockMethodCallHandler(channel, (call) async {
          switch (call.method) {
            case 'pending':
              return pending;
            case 'reserve':
              if (pending) return false;
              pending = true;
              return true;
            case 'resolve':
              pending = false;
              return true;
          }
          throw StateError('unexpected');
        });
  }

  testWidgets(
    'a bank-linked own account gets a transfer review without a payee check',
    (tester) async {
      journal();
      await services(tester);
      final original = stored;
      client.events.addAll([
        service({
          'directory': {
            'version': 6,
            'sources': [
              {
                'label': 'Compte courant',
                'recipients': [
                  {
                    'label': 'Livret A',
                    'own_account': true,
                    'can_check_limits': true,
                  },
                ],
              },
            ],
          },
        }),
        service({
          'limits': [
            {'kind': 'standard', 'maximum': 1200, 'inactive': false},
          ],
        }),
        workflow({
          'review': 3,
          'summary': 'From Primary · •••• 1000\nTo Livret · •••• 2000',
        }),
        workflow({}),
      ]);
      await tap(tester, 'Transfers');
      await tap(tester, 'Livret A');
      expect(find.text('Between your Fortuneo accounts'), findsOneWidget);
      expect(find.text('Check beneficiary name'), findsNothing);
      await tap(tester, 'New transfer');
      await tester.enterText(find.byType(TextField).first, '8.35');
      await tester.enterText(find.byType(TextField).last, 'Test');
      await tester.pumpAndSettle();
      await tap(tester, 'Review transfer');
      expect(find.textContaining('To Livret · •••• 2000'), findsOneWidget);
      expect((client.queries.last as ActionQuery).request, {
        'op': 'prepare_transfer',
        'version': 6,
        'source': 0,
        'target': 0,
        'minor': 835,
        'reference': 'Test',
        'timing': {'kind': 'standard'},
      });
      expect(pending, isFalse);
      await tap(tester, 'Cancel');
      expect((client.queries.last as ActionQuery).request['op'], 'discard');
      expect(pending, isFalse);
      expect(stored, same(original));
    },
  );

  for (final instant in [true, false]) {
    testWidgets(
      'review the selected execution type and exact timing (instant = $instant)',
      (tester) async {
        journal();
        await services(tester);
        client.events.addAll([
          service({
            'directory': {
              'version': 8,
              'sources': [
                {
                  'label': 'Debit',
                  'recipients': [
                    {
                      'label': 'Recipient',
                      'active': true,
                      'can_check_limits': true,
                    },
                  ],
                },
              ],
            },
          }),
          service({
            'limits': [
              for (final kind in ['standard', 'instant', 'scheduled'])
                {'kind': kind, 'maximum': 1200, 'inactive': false},
            ],
          }),
          workflow({'review': 1, 'summary': 'Check execution'}),
          if (instant) ...[
            workflow({'state': 'pending'}),
            workflow({'state': 'instant_pending'}),
            workflow({'state': 'instant_received'}),
          ] else
            workflow({}),
        ]);
        await tap(tester, 'Transfers');
        await tap(tester, 'Recipient');
        await tap(tester, 'New transfer');
        await tap(tester, 'Standard');
        await tap(tester, instant ? 'Instant' : 'Scheduled');
        if (!instant) {
          await tap(tester, 'Once');
          await tap(tester, 'Quarterly');
          await tap(tester, 'Choose first date');
          final calendar = MaterialLocalizations.of(
            tester.element(find.byType(DatePickerDialog)),
          );
          expect(
            calendar.formatCompactDate(DateTime(2027, 1, 23)),
            '23/01/2027',
          );
          expect(calendar.firstDayOfWeekIndex, 1);
          await tap(tester, 'OK');
        }
        await tester.enterText(find.byType(TextField).first, '8.35');
        await tester.enterText(find.byType(TextField).last, 'Test: 1/2?');
        await tester.pumpAndSettle();
        await tap(tester, 'Review transfer');
        final timing =
            (client.queries.last as ActionQuery).request['timing'] as Json;
        expect(timing['kind'], instant ? 'instant' : 'calendar');
        if (instant) {
          await tap(tester, 'Submit transfer');
          await tap(tester, 'Check status');
          expect(find.text('Delivery pending'), findsOneWidget);
          await tap(tester, 'Check status');
          expect(find.text('Payment received'), findsOneWidget);
        } else {
          expect(timing['period'], 'QUARTERLY');
          expect(timing['date'], matches(RegExp(r'^\d{4}-\d{2}-\d{2}$')));
          await tap(tester, 'Cancel');
          expect(pending, isFalse);
        }
      },
    );
  }
  testWidgets('a duplicate warning keeps reconciliation and cannot resubmit', (
    tester,
  ) async {
    journal();
    await services(tester);
    client.events.addAll([
      service({
        'directory': {
          'version': 8,
          'sources': [
            {
              'label': 'Debit',
              'recipients': [
                {
                  'label': 'Recipient',
                  'active': true,
                  'can_check_limits': true,
                },
              ],
            },
          ],
        },
      }),
      service({
        'limits': [
          {'kind': 'standard', 'maximum': 1200, 'inactive': false},
        ],
      }),
      workflow({'review': 1, 'summary': 'Check amount'}),
      workflow({
        'state': 'transfer_notice',
        'notice': 'Fortuneo flagged a possible duplicate.',
        'summary': 'Check amount',
      }),
      workflow({}),
    ]);
    await tap(tester, 'Transfers');
    await tap(tester, 'Recipient');
    await tap(tester, 'New transfer');
    await tester.enterText(find.byType(TextField).first, '10.20');
    await tester.enterText(find.byType(TextField).last, 'Test');
    await tester.pumpAndSettle();
    await tap(tester, 'Review transfer');
    await tap(tester, 'Submit transfer');
    expect(find.textContaining('possible duplicate'), findsOneWidget);
    expect(find.text('Check status'), findsNothing);
    expect(find.text('Submit transfer'), findsNothing);
    await tap(tester, 'Reviewed transfer');
    expect(find.text('Check amount'), findsOneWidget);
    expect(pending, isTrue);
    expect((client.queries.last as ActionQuery).request['op'], 'submit');
    await tap(tester, 'I checked in Fortuneo');
    await tap(tester, 'I verified the outcome');
    expect(pending, isFalse);
    expect((client.queries.last as ActionQuery).request['op'], 'reconciled');
  });
  testWidgets(
    'review, cancel and confirm a standard transfer before checking status',
    (tester) async {
      journal();
      await services(tester);
      final original = stored;
      client.events.addAll([
        service({
          'directory': {
            'version': 8,
            'sources': [
              {
                'label': 'Debit',
                'recipients': [
                  {
                    'label': 'Recipient',
                    'active': true,
                    'can_check_limits': true,
                  },
                ],
              },
            ],
          },
        }),
        service({
          'limits': [
            {'kind': 'standard', 'maximum': 1200, 'inactive': false},
          ],
        }),
        workflow({
          'purposes': ['Test purpose'],
        }),
        workflow({'review': 1, 'summary': 'First review'}),
        workflow({}),
        workflow({'review': 2, 'summary': 'Second review'}),
        workflow({'state': 'pending'}),
        workflow({'state': 'transfer_approved', 'summary': 'Second review'}),
        workflow({'status': 'PENDING_EXECUTION'}),
        workflow({'status': 'EXECUTED'}),
        workflow({}),
      ]);
      await tap(tester, 'Transfers');
      await tap(tester, 'Recipient');
      await tap(tester, 'New transfer');
      await tester.enterText(find.byType(TextField).first, '10.20');
      await tester.enterText(find.byType(TextField).last, 'Test');
      await tester.pumpAndSettle();
      await tap(tester, 'Destination des fonds');
      await tap(tester, 'Test purpose');
      await tap(tester, 'Review transfer');
      expect(
        (client.queries.last as ActionQuery).request['purpose'],
        'Test purpose',
      );
      expect((client.queries.last as ActionQuery).request['minor'], 1020);
      await tap(tester, 'Cancel');
      expect((client.queries.last as ActionQuery).request['op'], 'discard');
      expect(pending, isFalse);
      await tap(tester, 'Review transfer');
      await tap(tester, 'Submit transfer');
      expect((client.queries.last as ActionQuery).request, {
        'op': 'submit',
        'review': 2,
      });
      expect(pending, isTrue);
      await tap(tester, 'Check status');
      expect(find.text('Approval received'), findsOneWidget);
      await tap(tester, 'Reviewed transfer');
      expect(find.text('Second review'), findsOneWidget);
      await tap(tester, 'Check order status');
      expect((client.queries.last as ActionQuery).request, {
        'op': 'order_status',
      });
      expect(find.textContaining('PENDING_EXECUTION'), findsOneWidget);
      await tap(tester, 'Check order status');
      expect(find.textContaining('EXECUTED'), findsOneWidget);
      expect(find.textContaining('PENDING_EXECUTION'), findsNothing);
      expect(pending, isTrue);
      await tap(tester, 'I checked in Fortuneo');
      await tap(tester, 'Cancel');
      expect(pending, isTrue);
      await tap(tester, 'I checked in Fortuneo');
      await tap(tester, 'I verified the outcome');
      expect(pending, isFalse);
      expect(stored, same(original));
    },
  );

  testWidgets(
    'virtual card reveal is explicit, temporary and hidden on background',
    (tester) async {
      journal();
      await services(tester);
      final original = stored;
      final card = workflow({
        'number': '0000000000000000',
        'code': '000',
        'expiry': '2030-12-31',
        'active': false,
      });
      client.events.addAll([
        service({'active_card': true}),
        workflow({
          'version': 1,
          'cards': ['Test card'],
        }),
        workflow({'review': 2, 'summary': 'First review'}),
        workflow({}),
        workflow({
          'version': 3,
          'cards': ['Test card'],
        }),
        workflow({'review': 4, 'summary': 'Second review'}),
        workflow({'state': 'pending'}),
        workflow({'state': 'card_approved'}),
        card,
        card,
        card,
      ]);
      await tap(tester, 'Cards');
      await tap(tester, 'Create virtual card');
      await tap(tester, 'Source card');
      await tap(tester, 'Test card');
      await tap(tester, '1 month');
      await tap(tester, '2 months');
      await tester.enterText(find.byType(TextField), '50');
      await tester.pumpAndSettle();
      await tap(tester, 'Review virtual card');
      expect((client.queries.last as ActionQuery).request['months'], 2);
      await tap(tester, 'Cancel');
      await tap(tester, 'Source card');
      await tap(tester, 'Test card');
      await tap(tester, 'Review virtual card');
      await tap(tester, 'Request virtual card');
      await tap(tester, 'Check status');
      expect(find.textContaining('CVV'), findsNothing);
      await tap(tester, 'Reveal card');
      expect(find.textContaining('CVV'), findsOneWidget);
      await tap(tester, 'Hide card');
      await tap(tester, 'Reveal card');
      await tester.pump(const Duration(seconds: 31));
      expect(find.textContaining('CVV'), findsNothing);
      await tap(tester, 'Reveal card');
      tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.inactive);
      await tester.pump();
      expect(find.textContaining('CVV'), findsNothing);
      tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
      expect(stored, same(original));
    },
  );

  testWidgets(
    'forecast opens the chosen payment or deferred date without changing stored activity',
    (tester) async {
      await services(tester);
      final original = stored;
      await tap(tester, 'More');
      client.events.add(service({'report': []}));
      await tap(tester, 'Forecast');
      for (final (name, kind) in [
        ('Upcoming transfers and debits', 'upcoming'),
        ('Cheque holds', 'holds'),
        ('Pending card payments', 'authorizations'),
        ('Deferred card payments', 'deferred'),
      ]) {
        final detail = kind == 'authorizations' || kind == 'deferred';
        client.events.add(
          workflow({
            'version': 2,
            'rows': [
              {'title': 'Old', 'detail': '2026-01-03', 'minor': -300},
              {
                'title': 'Selected',
                'detail': '2026-01-04',
                'minor': 400,
                if (detail) 'edit': 'forecastDetail',
              },
            ],
          }),
        );
        await tap(tester, name);
        expect((client.queries.last as ActionQuery).request['page'], kind);
        if (detail) {
          client.events.add(
            workflow(
              kind == 'authorizations'
                  ? {
                      'info': ['Paris', 'Card · •••• 1234'],
                    }
                  : {
                      'rows': [
                        {'title': 'Shop', 'detail': '2026-01-02', 'minor': 400},
                      ],
                    },
            ),
          );
          await tester.enterText(find.byType(TextField), 'selected');
          await tester.pumpAndSettle();
          await tap(tester, 'Selected');
          expect((client.queries.last as ActionQuery).request, {
            'op': 'select',
            'version': 2,
            'index': 1,
          });
          expect(
            find.text(kind == 'authorizations' ? 'Paris' : 'Shop'),
            findsOneWidget,
          );
          await tap(tester, 'Close');
        }
        await tester.pageBack();
        await tester.pumpAndSettle();
      }
      expect(stored, same(original));
    },
  );

  testWidgets('operation SMS needs separate delivery and final approval', (
    tester,
  ) async {
    journal(unresolved: true);
    await services(tester);
    final original = stored;
    client.events.addAll([
      workflow({
        'state': 'choose_code',
        'codeReview': 5,
        'codeSummary': 'Example transfer',
        'phones': ['•• 12'],
      }),
      workflow({
        'state': 'enter_code',
        'codeReview': 5,
        'codeSummary': 'Example transfer',
        'phone': '•• 12',
      }),
      workflow({'state': 'transfer_approved', 'summary': 'Example transfer'}),
    ]);
    await tap(tester, 'More');
    await tap(tester, 'Approval status');
    await tap(tester, 'Check status');
    await tap(tester, '•• 12');
    await tap(tester, 'Cancel');
    expect((client.queries.last as ActionQuery).request['op'], 'approval');
    await tap(tester, '•• 12');
    await tap(tester, 'Send code');
    expect(calls, isEmpty);
    expect((client.queries.last as ActionQuery).request, {
      'op': 'request_operation_code',
      'review': 5,
      'index': 0,
    });
    expect(find.byType(TextField), findsNWidgets(6));
    expect(
      tester.widget<TextField>(find.byType(TextField).first).autofillHints,
      isNull,
    );
    await tester.enterText(find.byType(TextField).first, '012345');
    await tester.pumpAndSettle();
    await tap(tester, 'Review approval');
    await tap(tester, 'Cancel');
    expect(
      (client.queries.last as ActionQuery).request['op'],
      'request_operation_code',
    );
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.inactive);
    await tester.pump();
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
    await tester.pumpAndSettle();
    expect(
      tester
          .widget<FilledButton>(
            find.widgetWithText(FilledButton, 'Review approval'),
          )
          .onPressed,
      isNull,
    );
    await tester.enterText(find.byType(TextField).first, '012345');
    await tester.pumpAndSettle();
    await tap(tester, 'Review approval');
    await tap(tester, 'Approve operation');
    expect((client.queries.last as ActionQuery).request, {
      'op': 'confirm_operation_code',
      'review': 5,
    });
    expect(find.text('Approval received'), findsOneWidget);
    expect(stored, same(original));
  });

  testWidgets('pending approval withdrawal is separate from reconciliation', (
    tester,
  ) async {
    journal(unresolved: true);
    await services(tester);
    client.events.addAll([
      workflow({
        'state': 'pending',
        'withdrawReview': 7,
        'withdrawSummary': 'Example card approval',
      }),
      workflow({'state': 'approval_canceled'}),
    ]);
    await tap(tester, 'More');
    await tap(tester, 'Approval status');
    await tap(tester, 'Check status');
    expect(find.text('I checked in Fortuneo'), findsNothing);
    await tap(tester, 'Withdraw pending approval');
    expect(find.textContaining('Example card approval'), findsOneWidget);
    await tap(tester, 'Cancel');
    expect((client.queries.last as ActionQuery).request['op'], 'approval');
    await tap(tester, 'Withdraw pending approval');
    await tap(tester, 'Withdraw approval');
    expect((client.queries.last as ActionQuery).request, {
      'op': 'withdraw_approval',
      'review': 7,
    });
    expect(find.text('Approval cancelled'), findsOneWidget);
    expect(find.text('Withdraw pending approval'), findsNothing);
    expect(find.text('I checked in Fortuneo'), findsOneWidget);
  });

  testWidgets('an unresolved operation blocks new requests across restarts', (
    tester,
  ) async {
    journal(unresolved: true);
    await services(tester);
    client.events.addAll([error('unavailable'), workflow({})]);
    await tap(tester, 'More');
    await tap(tester, 'Approval status');
    await tap(tester, 'Check status');
    expect(find.textContaining('Outcome unknown'), findsOneWidget);
    await tap(tester, 'I checked in Fortuneo');
    await tap(tester, 'I verified the outcome');
    await tap(tester, 'More');
    await tap(tester, 'Approval status');
    expect(find.textContaining('No operation awaiting'), findsOneWidget);
  });
  testWidgets(
    'inbox opens text and the bank name check uses only the chosen pair',
    (tester) async {
      await services(tester);
      final original = stored;
      client.events.addAll([
        page('read'),
        workflow({'title': 'Mail', 'text': 'Plain text'}),
        workflow({'version': 2, 'rows': []}),
        choices(),
        service({'limits': []}),
        workflow({'title': 'Checked', 'text': 'Name matches'}),
      ]);
      await tap(tester, 'More');
      await tap(tester, 'Inbox');
      await tap(tester, 'Synthetic entry');
      expect(find.text('Plain text'), findsOneWidget);
      await tap(tester, 'Back to inbox');
      expect(find.text('No entries to display.'), findsOneWidget);
      await tester.pageBack();
      await tester.pumpAndSettle();
      await tap(tester, 'Beneficiaries');
      await tap(tester, 'River · Test bank');
      await tap(tester, 'Check beneficiary name');
      expect(find.text('Name matches'), findsOneWidget);
      expect((client.queries.last as ActionQuery).request, {
        'op': 'verify',
        'version': 8,
        'source': 0,
        'target': 1,
      });
      expect(stored, same(original));
    },
  );
  testWidgets('a close match only replaces the name after explicit review', (
    tester,
  ) async {
    await services(tester);
    final original = stored;
    client.events.addAll([
      choices(),
      service({'limits': []}),
      workflow({
        'title': 'Close match',
        'text': 'Review the name',
        'correction': {
          'review': 7,
          'previous': 'River',
          'suggested': 'River Test',
          'iban': '****5678',
        },
      }),
      workflow({'result': 'New name confirmed'}),
      choices(),
    ]);
    await tap(tester, 'Beneficiaries');
    await tap(tester, 'River · Test bank');
    await tap(tester, 'Check beneficiary name');
    final before = client.queries.length;
    await tap(tester, 'Review suggested name');
    expect(find.text('River Test'), findsOneWidget);
    expect(find.text('****5678'), findsOneWidget);
    await tap(tester, 'Cancel');
    expect(client.queries, hasLength(before));
    await tap(tester, 'Review suggested name');
    await tap(tester, 'Replace name');
    expect(client.queries, hasLength(before + 2));
    expect((client.queries[before] as ActionQuery).request, {
      'op': 'replace_beneficiary_name',
      'review': 7,
    });
    expect(client.queries.last, isA<DirectoryQuery>());
    expect(find.text('Review suggested name'), findsNothing);
    expect(find.text('New name confirmed'), findsOneWidget);
    expect(stored, same(original));
  });
  testWidgets('inbox totals follow the filter and tags follow the message', (
    tester,
  ) async {
    await services(tester);
    final original = stored;
    client.events.addAll([
      workflow({
        'version': 1,
        'total': 14,
        'unreadCount': 1,
        'pages': 2,
        'more': true,
        'rows': [
          {
            'title': 'Update',
            'edit': 'read',
            'tag': 'Avis',
            'detail': '2026-03-01',
            'unread': true,
          },
        ],
      }),
      workflow({'title': 'Update', 'text': 'Test body', 'tag': 'Avis'}),
      workflow({'version': 2, 'total': 14, 'rows': []}),
      workflow({'version': 3, 'total': 1, 'rows': []}),
    ]);
    await tap(tester, 'More');
    await tap(tester, 'Inbox');
    expect(find.text('14 messages · 1 unread'), findsOneWidget);
    expect(find.text('Page 1 of 2'), findsOneWidget);
    expect(find.text('Avis · 01/03/2026'), findsOneWidget);
    await tap(tester, 'Update');
    expect(find.text('Avis'), findsOneWidget);
    expect(find.text('14 messages · 1 unread'), findsNothing);
    await tap(tester, 'Back to inbox');
    expect(find.text('14 messages'), findsOneWidget);
    expect(find.text('14 messages · 1 unread'), findsNothing);
    await tap(tester, 'Unread only');
    expect(find.text('1 unread message'), findsOneWidget);
    expect(find.text('14 messages'), findsNothing);
    expect(stored, original);
  });
  testWidgets(
    'paged inbox keeps the unread filter and refreshes after composing',
    (tester) async {
      await services(tester);
      Object empty(int v) => workflow({'version': v, 'rows': [], 'more': true});
      client.events.addAll([
        empty(1),
        empty(2),
        empty(3),
        empty(4),
        page('message'),
        empty(6),
      ]);
      await tap(tester, 'More');
      await tap(tester, 'Inbox');
      await tap(tester, 'Unread only');
      await tester.tap(find.byTooltip('Next page'));
      await tester.pumpAndSettle();
      expect((client.queries.last as ActionQuery).request, {
        'op': 'mailbox',
        'page': 2,
        'unread': true,
      });
      await tester.tap(find.byTooltip('Previous page'));
      await tester.pumpAndSettle();
      await tap(tester, 'Write to Fortuneo');
      await tester.pageBack();
      await tester.pumpAndSettle();
      expect((client.queries.last as ActionQuery).request, {
        'op': 'mailbox',
        'page': 1,
        'unread': true,
      });
    },
  );
  testWidgets(
    'inbox exports only the selected attachment and reviews deletion',
    (tester) async {
      await services(tester);
      final original = stored;
      const channel = MethodChannel('hoardling/export');
      final writes = <String>[];
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
          .setMockMethodCallHandler(channel, (call) async {
            writes.add(call.method);
            return null;
          });
      final detail = workflow({
        'title': 'Letter',
        'date': 'Today',
        'text': 'Plain text',
        'deletable': true,
        'files': ['One', 'Two'],
      });
      client.events.addAll([
        page('read'),
        detail,
        workflow({
          'archive': base64Encode([1, 2]),
          'extension': 'png',
        }),
        workflow({'version': 2, 'summary': 'Check removal'}),
        page('read', version: 3),
        detail,
        workflow({'version': 4, 'summary': 'Check removal'}),
        workflow({'result': 'Deleted'}),
      ]);
      await tap(tester, 'More');
      await tap(tester, 'Inbox');
      await tap(tester, 'Synthetic entry');
      expect(writes, isEmpty);
      await tap(tester, 'Two');
      expect((client.queries.last as ActionQuery).request, {
        'op': 'attachment',
        'version': 1,
        'index': 0,
        'file': 1,
      });
      expect(writes, ['attachment_png']);
      await tap(tester, 'Delete from inbox');
      expect((client.queries.last as ActionQuery).request['input'], 'delete');
      await tap(tester, 'Cancel');
      expect((client.queries.last as ActionQuery).request['op'], 'mailbox');
      await tap(tester, 'Synthetic entry');
      await tap(tester, 'Delete from inbox');
      await tap(tester, 'Delete message');
      expect((client.queries.last as ActionQuery).request, {
        'op': 'confirm',
        'version': 4,
      });
      expect(find.text('Deleted'), findsOneWidget);
      expect(stored, same(original));
    },
  );

  testWidgets('a pending request permits a reviewed text response', (
    tester,
  ) async {
    await services(tester);
    client.events.addAll([
      page('read'),
      workflow({
        'title': 'Missing pages',
        'text': 'Please respond',
        'reply': true,
        'uploads': false,
      }),
      workflow({'summary': 'The response', 'version': 2}),
      workflow({'result': 'Response received'}),
    ]);
    await tap(tester, 'More');
    await tap(tester, 'Pending requests');
    await tap(tester, 'Synthetic entry');
    await tap(tester, 'Reply to request');
    expect(find.text('Attach file'), findsNothing);
    await tester.enterText(find.byType(TextField), 'Response');
    await tester.pumpAndSettle();
    await tap(tester, 'Review');
    expect((client.queries.last as ActionQuery).request['input'], 'Response');
    await tap(tester, 'Send message');
    expect(find.text('Response received'), findsOneWidget);
  });

  testWidgets(
    'files stay local until review, can be removed and need confirmation',
    (tester) async {
      await services(tester);
      final original = stored;
      const channel = MethodChannel('hoardling/export');
      final data = Uint8List.fromList(utf8.encode('%PDF-1.6'));
      final limits = <int>[];
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
          .setMockMethodCallHandler(channel, (call) async {
            expect(call.method, 'pick');
            limits.add(call.arguments as int);
            if (limits.length == 1) return null;
            if (limits.length == 2) {
              throw PlatformException(code: 'unavailable');
            }
            return {'name': 'Test.pdf', 'bytes': data};
          });
      client.events.addAll([
        workflow({
          'version': 1,
          'rows': [
            {
              'title': 'Proof',
              'detail': 'Example',
              'edit': 'message',
              'procedure': 'Add a document',
              'required': true,
              'uploads': true,
            },
          ],
        }),
        workflow({'summary': 'Document 1.pdf', 'version': 2}),
        workflow({'result': 'Accepted'}),
      ]);
      await tap(tester, 'More');
      await tap(tester, 'Write to Fortuneo');
      await tap(tester, 'Proof');
      expect(find.text('Add a document'), findsOneWidget);
      await tester.enterText(find.byType(TextField), 'Hello');
      await tester.pumpAndSettle();
      expect(
        tester
            .widget<FilledButton>(find.widgetWithText(FilledButton, 'Review'))
            .onPressed,
        isNull,
      );
      await tap(tester, 'Attach file');
      await tap(tester, 'Attach file');
      expect(find.textContaining('Could not read'), findsOneWidget);
      await tap(tester, 'Attach file');
      await tap(tester, 'Attach file');
      expect(find.textContaining('Choose a different file'), findsOneWidget);
      expect(limits.last, 10 * 1024 * 1024 - data.length);
      await tester.ensureVisible(find.byTooltip('Remove attachment'));
      await tester.tap(find.byTooltip('Remove attachment'));
      await tester.pumpAndSettle();
      expect(find.text('Test.pdf'), findsNothing);
      await tap(tester, 'Attach file');
      expect(client.queries, hasLength(1));
      await tap(tester, 'Review');
      final review = (client.queries.last as ActionQuery).request;
      expect(review['op'], 'compose');
      expect(review['files'], [
        ['Test.pdf', base64Encode(data)],
      ]);
      await tap(tester, 'Send message');
      expect((client.queries.last as ActionQuery).request, {
        'op': 'confirm',
        'version': 2,
      });
      expect(stored, same(original));
    },
  );

  testWidgets('filter keeps the original selection index', (tester) async {
    await services(tester);
    client.events.addAll([
      workflow({
        'version': 7,
        'rows': [
          {'title': 'Alpha', 'detail': 'Topic', 'edit': 'message'},
          {'title': 'Beta', 'detail': 'Topic', 'edit': 'message'},
        ],
      }),
      workflow({'version': 8, 'summary': 'Check message'}),
    ]);
    await tap(tester, 'More');
    await tap(tester, 'Write to Fortuneo');
    await tester.enterText(find.byType(TextField).last, 'z');
    await tester.pumpAndSettle();
    expect(find.text('No matching entries.'), findsOneWidget);
    await tester.enterText(find.byType(TextField).last, 'beta');
    await tester.pumpAndSettle();
    await tap(tester, 'Beta');
    await tester.enterText(find.byType(TextField).last, 'Message');
    await tester.pumpAndSettle();
    await tap(tester, 'Review');
    expect((client.queries.last as ActionQuery).request['index'], 1);
  });
  testWidgets('edits require a one-use review and cannot resend on error', (
    tester,
  ) async {
    await services(tester);
    for (final (name, edit) in [
      ('Write to Fortuneo', 'message'),
      ('Alert thresholds', 'amount'),
      ('Geographic protection', 'region'),
    ]) {
      client.events.addAll([
        page(edit),
        workflow({'version': 2, 'summary': 'Check this change'}),
        edit == 'amount'
            ? error('unavailable')
            : workflow({'result': 'Accepted'}),
      ]);
      await tap(tester, 'More');
      await tap(tester, name);
      await tap(tester, 'Synthetic entry');
      if (edit == 'region') {
        await tap(tester, 'Geographic blocking');
      } else {
        await tester.enterText(
          find.byType(TextField),
          edit == 'amount' ? '5.20' : 'Question',
        );
        await tester.pumpAndSettle();
      }
      await tap(tester, 'Review');
      expect(find.text('Check this change'), findsOneWidget);
      expect((client.queries.last as ActionQuery).request['op'], 'review');
      await tap(tester, edit == 'message' ? 'Send message' : 'Confirm change');
      expect((client.queries.last as ActionQuery).request, {
        'op': 'confirm',
        'version': 2,
      });
      expect(
        find.text(edit == 'amount' ? 'Synthetic failure.' : 'Accepted'),
        findsOneWidget,
      );
      expect(find.text('Confirm change'), findsNothing);
      await tester.pageBack();
      await tester.pumpAndSettle();
    }
  });
  testWidgets('card alert delivery and threshold each require review', (
    tester,
  ) async {
    await services(tester);
    for (final choice in ['SMS', '150\u00a0€']) {
      client.events.addAll([
        workflow({
          'version': 1,
          'rows': [
            {
              'title': 'Paiements en ligne',
              'detail': 'Example',
              'edit': 'cardAlert',
              'channels': ['PUSH'],
              'levels': [0, 150, 200],
              'level': choice == 'SMS' ? null : 200,
              'smsPricing': true,
            },
          ],
        }),
        workflow({'version': 2, 'summary': 'All cards'}),
        workflow({'result': 'Alert updated'}),
      ]);
      await tap(tester, 'More');
      await tap(tester, 'Alert thresholds');
      await tap(tester, 'Paiements en ligne');
      expect(find.text('Turn off'), findsOneWidget);
      expect(find.textContaining('charges for SMS'), findsOneWidget);
      if (choice == 'SMS') {
        await tap(tester, 'Cancel');
        expect((client.queries.last as ActionQuery).request['op'], 'open');
        await tap(tester, 'Paiements en ligne');
      }
      await tap(tester, choice);
      expect((client.queries.last as ActionQuery).request, {
        'op': 'review',
        'index': 0,
        'version': 1,
        'input': choice == 'SMS' ? 'SMS' : '150',
      });
      expect(find.text('All cards'), findsOneWidget);
      await tap(tester, 'Confirm change');
      expect(find.text('Alert updated'), findsOneWidget);
      await tester.pageBack();
      await tester.pumpAndSettle();
    }
  });
  testWidgets('cancel and lock both discard a review', (tester) async {
    await services(tester);
    client.events.addAll([
      page('amount'),
      workflow({'version': 2, 'summary': '5 EUR'}),
      page('amount', version: 3),
      workflow({'version': 4, 'summary': '5 EUR'}),
    ]);
    await tap(tester, 'More');
    await tap(tester, 'Alert thresholds');
    for (final lock in [false, true]) {
      await tap(tester, 'Synthetic entry');
      await tester.enterText(find.byType(TextField), '5');
      await tester.pumpAndSettle();
      await tap(tester, 'Review');
      if (lock) {
        await leave(tester);
        await tester.pumpAndSettle();
        expect(find.text('Unlock with biometrics'), findsOneWidget);
      } else {
        await tap(tester, 'Cancel');
      }
    }
    expect(
      client.queries.whereType<ActionQuery>().any(
        (q) => q.request['op'] == 'confirm',
      ),
      isFalse,
    );
  });

  testWidgets('weekly card options expand without requesting a bank change', (
    tester,
  ) async {
    await services(tester);
    final original = stored;
    client.events.addAll([
      service({'active_card': true}),
      workflow({
        'version': 1,
        'rows': [
          {
            'title': 'Temporary · Weekly payments',
            'options': [20000, 30000],
          },
        ],
      }),
    ]);
    await tap(tester, 'Cards');
    await tap(tester, 'Card limits');
    expect(find.text('200,00\u00a0€'), findsNothing);
    await tap(tester, 'Temporary · Weekly payments');
    expect(find.text('200,00\u00a0€'), findsOneWidget);
    expect(find.text('300,00\u00a0€'), findsOneWidget);
    expect(client.queries, hasLength(2));
    expect((client.queries.last as ActionQuery).request['page'], 'limits');
    expect(stored, same(original));
  });

  testWidgets('approval device list is read on demand outside saved balances', (
    tester,
  ) async {
    await services(tester);
    final original = stored;
    client.events.add(
      workflow({
        'version': 1,
        'rows': [
          {'title': 'Test phone', 'detail': 'Added · 2026-01-01'},
        ],
      }),
    );
    await tap(tester, 'More');
    await tap(tester, 'Approval devices');
    expect((client.queries.single as ActionQuery).request['page'], 'devices');
    expect(find.text('Test phone'), findsOneWidget);
    expect(stored, same(original));
  });

  testWidgets('statements use the selected document type until reset', (
    tester,
  ) async {
    await services(tester);
    for (final version in [1, 2, 3]) {
      client.events.add(
        workflow({
          'version': version,
          'rows': [],
          'kinds': ['Relevé de compte'],
          'limit': '100',
        }),
      );
    }
    await tap(tester, 'More');
    await tap(tester, 'Statements');
    expect(find.textContaining('Up to 100 results'), findsOneWidget);
    for (final name in ['Relevé de compte', 'All documents']) {
      await tester.tap(find.byType(DropdownButtonFormField<String>));
      await tester.pumpAndSettle();
      await tester.tap(find.text(name).last);
      await tester.pumpAndSettle();
      expect(
        (client.queries.last as ActionQuery).request['kind'],
        name == 'All documents' ? null : name,
      );
    }
  });
  testWidgets('direct debit filters constrain mandates and clear on reset', (
    tester,
  ) async {
    await services(tester);
    for (final version in [1, 2, 3]) {
      client.events.add(
        workflow({
          'version': version,
          'rows': [],
          'creditors': [
            {
              'code': 'alpha',
              'name': 'Example',
              'mandates': ['M+1'],
            },
            {
              'code': 'beta',
              'name': 'Other',
              'mandates': ['M2'],
            },
          ],
        }),
      );
    }
    await tap(tester, 'More');
    await tap(tester, 'Direct debit search');
    await tap(tester, 'Filter direct debits');
    for (final label in ['Example · alpha', 'M+1']) {
      await tester.tap(find.byType(DropdownButtonFormField<String>).last);
      await tester.pumpAndSettle();
      expect(find.text('M2'), findsNothing);
      await tester.tap(find.text(label).last);
      await tester.pumpAndSettle();
    }
    await tester.enterText(find.byType(TextField).first, '12');
    await tester.enterText(find.byType(TextField).last, '10');
    await tester.pumpAndSettle();
    expect(find.text('Maximum is below minimum.'), findsOneWidget);
    await tester.enterText(find.byType(TextField).last, '100');
    await tester.pumpAndSettle();
    await tap(tester, 'Search direct debits');
    final request = (client.queries.last as ActionQuery).request;
    expect(request['creditor'], 'alpha');
    expect(request['mandate'], 'M+1');
    expect(request['minimum'], 12);
    expect(request['maximum'], 100);
    await tap(tester, 'Clear filters');
    expect((client.queries.last as ActionQuery).request['creditor'], isNull);
    expect(find.text('Clear filters'), findsNothing);
  });
  testWidgets('protected statements only send an explicitly verified code', (
    tester,
  ) async {
    await services(tester);
    final original = stored;
    client.events.addAll([
      page('pdf'),
      workflow({'challenge': 1}),
      workflow({'cancelled': true}),
      workflow({'challenge': 2}),
      workflow({'verified': true}),
    ]);
    await tap(tester, 'More');
    await tap(tester, 'Statements');
    await tap(tester, 'Synthetic entry');
    await tap(tester, 'Cancel');
    expect(
      (client.queries.last as ActionQuery).request.containsKey('code'),
      isFalse,
    );
    await tap(tester, 'Synthetic entry');
    expect(find.byType(TextField), findsNWidgets(6));
    await tester.enterText(find.byType(TextField).first, '012345');
    await tester.pumpAndSettle();
    expect((client.queries.last as ActionQuery).request['op'], 'select');
    await tap(tester, 'Verify document');
    expect((client.queries.last as ActionQuery).request, {
      'op': 'document_code',
      'version': 1,
      'index': 0,
      'challenge': 2,
      'code': '012345',
    });
    expect(find.textContaining('Document unlocked'), findsOneWidget);
    expect(stored, same(original));
  });
  testWidgets('statement PDFs use the private file picker after selection', (
    tester,
  ) async {
    await services(tester);
    final original = stored;
    const channel = MethodChannel('hoardling/export');
    final writes = <String>[];
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
        .setMockMethodCallHandler(channel, (call) async {
          writes.add(call.method);
          return null;
        });
    client.events.addAll([
      page('pdf'),
      workflow({'archive': base64Encode(utf8.encode('%PDF-1.6'))}),
    ]);
    await tap(tester, 'More');
    await tap(tester, 'Statements');
    expect(writes, isEmpty);
    await tap(tester, 'Synthetic entry');
    expect((client.queries.last as ActionQuery).request, {
      'op': 'select',
      'version': 1,
      'index': 0,
    });
    expect(writes, ['pdf']);
    expect(stored, same(original));
  });
  testWidgets(
    'bank history searches a temporary list without saving or reloading',
    (tester) async {
      await services(tester);
      final original = stored;
      client.events.add(
        workflow({
          'rows': [
            {
              'title': 'Café',
              'day': '04/04/2026',
              'value': '05/04/2026',
              'minor': -112,
            },
            {
              'title': 'Incoming',
              'day': '03/04/2026',
              'value': '03/04/2026',
              'minor': 4100,
            },
          ],
        }),
      );
      await tap(tester, 'More');
      await tap(tester, 'Search bank history');
      expect(client.queries, isEmpty);
      await tap(tester, 'Load activity');
      final q = (client.queries.single as ActionQuery).request;
      expect(q['op'], 'archive');
      expect(q['account'], 0);
      expect(find.text('−1,12\u00a0€'), findsOneWidget);
      expect(find.textContaining('Value 05/04/2026'), findsOneWidget);
      expect(find.text('+41,00\u00a0€'), findsOneWidget);
      await tap(tester, 'Credits');
      expect(find.text('Café'), findsNothing);
      await tap(tester, 'Debits');
      expect(find.text('Incoming'), findsNothing);
      final filter = find.byType(TextField);
      await tester.enterText(filter, 'caf');
      await tester.pumpAndSettle();
      expect(find.text('Café'), findsOneWidget);
      await tester.enterText(filter, '07/04');
      await tester.pumpAndSettle();
      expect(find.text('No matching entries.'), findsOneWidget);
      await tester.enterText(filter, '05/04');
      await tester.pumpAndSettle();
      expect(find.text('Café'), findsOneWidget);
      expect(client.queries, hasLength(1));
      expect(stored, same(original));
    },
  );

  testWidgets('history export waits for a format and a deliberate download', (
    tester,
  ) async {
    await services(tester);
    final original = stored;
    const channel = MethodChannel('hoardling/export');
    final writes = <List<int>>[];
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
        .setMockMethodCallHandler(channel, (call) async {
          writes.add(List.of(call.arguments as Uint8List));
          return null;
        });
    client.events.add(
      workflow({
        'archive': base64Encode([80, 75, 3, 4]),
      }),
    );
    await tap(tester, 'More');
    await tap(tester, 'Export history');
    expect(client.queries, isEmpty);
    await tap(tester, 'TXT');
    await tap(tester, 'Download ZIP');
    expect((client.queries.single as ActionQuery).request['format'], 'txt');
    expect(writes.single, [80, 75, 3, 4]);
    expect(stored, same(original));
  });

  testWidgets('lock discards a late directory response', (tester) async {
    await services(tester);
    final response = Completer<Object>();
    client.events.add(response.future);
    await tester.tap(find.text(load));
    await tester.pump();
    await leave(tester);
    response.complete(choices());
    await tester.pumpAndSettle();
    expect(find.text('Everyday'), findsNothing);
    expect(client.pauses.last, (1, true));
  });

  testWidgets('retired accounts are ignored on unlock and removed on save', (
    tester,
  ) async {
    stored = utf8.encode(
      jsonEncode({'demo-current': reading(), 'demo-savings': {}}),
    );
    await open(tester);
    expect(find.text('1\u202f234,56\u00a0€'), findsNothing);
    client.events.addAll(['done', result(500)]);
    await tap(tester, 'Sign in to Fortuneo');
    expect((jsonDecode(utf8.decode(stored!)) as Map).keys, ['fortuneo']);
  });

  testWidgets('bank picker offers only real providers', (tester) async {
    await open(tester);
    await tester.tap(find.byTooltip('Choose your bank'));
    await tester.pumpAndSettle();
    expect(find.text('Banking demo'), findsNothing);
    expect(find.text('Open Fortuneo website'), findsNothing);
    expect(find.byType(ListTile), findsOneWidget);
    expect(client.starts, 0);
  });

  testWidgets(
    'choosing a bank scopes the saved reading and pauses the previous session',
    (tester) async {
      final other = _Client()..events.addAll(['done', result(777)]);
      await tester.pumpWidget(
        HoardlingApp(
          storage: channel,
          banks: [FortuneoReader(client), _SecondBank(other)],
        ),
      );
      await tester.pumpAndSettle();
      await tap(tester, 'Protect with biometrics');
      await tap(tester, 'Test Bank');
      expect(other.starts, 0);
      await tap(tester, 'Sign in to Test Bank');
      expect(find.text('7,77\u00a0€'), findsOneWidget);
      await tester.binding.handlePopRoute();
      await tester.pumpAndSettle();
      expect(other.closed, isEmpty);
      expect(other.pauses.last, (1, true));
      expect(find.textContaining('Saved '), findsOneWidget);
      await tap(tester, 'Fortuneo');
      expect(find.text('7,77\u00a0€'), findsNothing);
      expect(client.starts, 0);
      await tester.tap(find.byTooltip('Choose your bank'));
      await tester.pumpAndSettle();
      await tap(tester, 'Test Bank');
      expect(find.text('7,77\u00a0€'), findsOneWidget);
      expect(other.starts, 1);
    },
  );

  Future<void> request(WidgetTester tester, {bool shareSms = true}) async {
    await open(tester);
    client.events.addAll([
      {'prompt': 'confirm'},
      {'prompt': 'code'},
      'done',
      result(987),
    ]);
    await action(tester, 'Sign in to Fortuneo');
    expect(calls, isEmpty);
    expect(
      tester.widget<SwitchListTile>(find.byType(SwitchListTile)).value,
      isFalse,
    );
    if (shareSms) await action(tester, 'Fill from SMS');
    await action(tester, 'Request one SMS');
    expect(calls, shareSms ? ['start', 'read'] : isEmpty);
    expect(client.answers, ['yes']);
  }

  for (final split in [false, true]) {
    testWidgets(
      'Android fills ${split ? "six digits" : "one code"} without requesting SMS access',
      (tester) async {
        await request(tester, shareSms: false);
        final fields = tester
            .widgetList<TextField>(find.byType(TextField))
            .toList();
        final ids = tester
            .stateList<EditableTextState>(find.byType(EditableText))
            .map((f) => f.autofillId)
            .toList();
        expect(tester.testTextInput.setClientArgs!['fields'], hasLength(6));
        const code = '012345';
        for (var i = 0; i < 6; i++) {
          expect(fields[i].autofillHints, contains('smsOTPCode${i + 1}'));
        }
        await tester.binding.defaultBinaryMessenger.handlePlatformMessage(
          'flutter/textinput',
          const JSONMethodCodec().encodeMethodCall(
            MethodCall('TextInputClient.updateEditingStateWithTag', [
              0,
              {
                if (split)
                  for (var i = 0; i < 6; i++)
                    ids[i]: TextEditingValue(text: code[i]).toJSON()
                else
                  ids.first: const TextEditingValue(text: code).toJSON(),
              },
            ]),
          ),
          (_) {},
        );
        await tester.pump();
        expect(fields.map((f) => f.controller!.text), code.split(''));
        expect(client.answers, ['yes']);
        await tap(tester, 'Verify sign-in');
        expect(client.answers, ['yes', code]);
        expect(calls, isEmpty);
      },
    );
  }

  testWidgets(
    'automatic SMS persists, waits for verification and can be disabled',
    (tester) async {
      var enabled = false;
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
          .setMockMethodCallHandler(sms, (call) async {
            calls.add(call.method);
            switch (call.method) {
              case 'enableAutomatic':
                enabled = true;
                return 'enabled';
              case 'disableAutomatic':
                enabled = false;
                return 'disabled';
              case 'automaticEnabled':
                return enabled ? 'enabled' : 'disabled';
              case 'readAutomatic':
                return '012345';
            }
            return null;
          });
      await open(tester);
      for (var attempt = 0; attempt < 3; attempt++) {
        client.events.addAll([
          {'prompt': 'confirm'},
          {'prompt': 'code'},
        ]);
        await action(tester, 'Sign in to Fortuneo');
        expect(
          tester.widget<CheckboxListTile>(find.byType(CheckboxListTile)).value,
          attempt != 0,
        );
        if (attempt != 1) await action(tester, 'Autofill future sign-ins');
        expect(
          find.text('Fill from SMS'),
          attempt == 2 ? findsOneWidget : findsNothing,
        );
        expect(client.answers.length, attempt);
        await action(tester, 'Request one SMS');
        expect(client.answers, List.filled(attempt + 1, 'yes'));
        expect(
          find.textContaining('Code filled'),
          attempt == 2 ? findsNothing : findsOneWidget,
        );
        await tap(tester, 'Cancel');
      }
      expect(calls, [
        'automaticEnabled',
        'enableAutomatic',
        'startAutomatic',
        'readAutomatic',
        'stop',
        'automaticEnabled',
        'startAutomatic',
        'readAutomatic',
        'stop',
        'automaticEnabled',
        'disableAutomatic',
      ]);
    },
  );

  testWidgets(
    'automatic SMS denial leaves sign-in manual without requesting a second prompt',
    (tester) async {
      await open(tester);
      client.events.addAll([
        {'prompt': 'confirm'},
        {'prompt': 'code'},
        'done',
        result(987),
      ]);
      await action(tester, 'Sign in to Fortuneo');
      await action(tester, 'Autofill future sign-ins');
      expect(find.textContaining('SMS access unavailable'), findsOneWidget);
      expect(client.answers, isEmpty);
      await action(tester, 'Request one SMS');
      expect(client.answers, ['yes']);
      await tester.enterText(find.byType(TextField).first, '012345');
      await tester.pump();
      await tap(tester, 'Verify sign-in');
      expect(client.answers, ['yes', '012345']);
      expect(calls, ['enableAutomatic']);
    },
  );

  testWidgets(
    'automatic SMS respects manual edits and cannot submit on arrival',
    (tester) async {
      final arriving = Completer<String?>();
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
          .setMockMethodCallHandler(sms, (call) async {
            calls.add(call.method);
            if (call.method == 'automaticEnabled') return 'enabled';
            if (call.method == 'readAutomatic') return arriving.future;
            return null;
          });
      await open(tester);
      client.events.addAll([
        {'prompt': 'confirm'},
        {'prompt': 'code'},
        'done',
        result(987),
      ]);
      await action(tester, 'Sign in to Fortuneo');
      await action(tester, 'Request one SMS');
      await tester.enterText(find.byType(TextField).first, '012345');
      await tester.pump();
      expect(calls.last, 'stop');
      arriving.complete('999999');
      await tester.pump();
      expect(client.answers, ['yes']);
      await tap(tester, 'Verify sign-in');
      expect(client.answers, ['yes', '012345']);
      expect(utf8.decode(stored!), isNot(contains('012345')));
    },
  );

  testWidgets('an unmatched SMS leaves autofill listening for the sign-in', (
    tester,
  ) async {
    final first = Completer<String?>();
    final second = Completer<String?>();
    final messages = [first, second];
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
        .setMockMethodCallHandler(sms, (call) async {
          if (call.method == 'automaticEnabled') return 'enabled';
          if (call.method == 'readAutomatic') {
            return messages.removeAt(0).future;
          }
          return null;
        });
    await open(tester);
    client.events.addAll([
      {'prompt': 'confirm'},
      {'prompt': 'code'},
      'done',
      result(987),
    ]);
    await action(tester, 'Sign in to Fortuneo');
    await action(tester, 'Request one SMS');
    expect(find.textContaining('Waiting for a Fortuneo'), findsOneWidget);
    first.complete('unmatched');
    await tester.pump();
    expect(find.textContaining('Still listening'), findsOneWidget);
    second.complete('012345');
    await tester.pump();
    expect(find.textContaining('Code filled'), findsOneWidget);
    expect(
      tester
          .widgetList<TextField>(find.byType(TextField))
          .map((f) => f.controller!.text),
      '012345'.split(''),
    );
    expect(client.answers, ['yes']);
    await tap(tester, 'Verify sign-in');
    expect(client.answers, ['yes', '012345']);
  });

  testWidgets('automatic SMS timeout keeps manual input available', (
    tester,
  ) async {
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
        .setMockMethodCallHandler(
          sms,
          (call) async => call.method == 'automaticEnabled' ? 'enabled' : null,
        );
    await open(tester);
    client.events.addAll([
      {'prompt': 'confirm'},
      {'prompt': 'code'},
    ]);
    await action(tester, 'Sign in to Fortuneo');
    await action(tester, 'Request one SMS');
    expect(find.textContaining('Autofill stopped'), findsOneWidget);
    expect(find.byType(TextField), findsNWidgets(6));
    expect(client.answers, ['yes']);
    await tap(tester, 'Cancel');
  });

  testWidgets('choosing the SMS prompt affects one request only', (
    tester,
  ) async {
    await open(tester);
    client.events.addAll([
      {'prompt': 'confirm'},
      {'prompt': 'code'},
      {'prompt': 'confirm'},
      {'prompt': 'code'},
    ]);
    await action(tester, 'Sign in to Fortuneo');
    await action(tester, 'Fill from SMS');
    await action(tester, 'Request one SMS');
    await tap(tester, 'Cancel');
    expect(calls, ['start', 'read', 'stop']);
    calls.clear();
    await action(tester, 'Sign in to Fortuneo');
    expect(
      tester.widget<SwitchListTile>(find.byType(SwitchListTile)).value,
      isFalse,
    );
    await action(tester, 'Request one SMS');
    await tap(tester, 'Cancel');
    expect(calls, isEmpty);
    expect(client.answers, ['yes', 'yes']);
  });

  testWidgets(
    'consented SMS fills six digits behind the lock and waits for verification',
    (tester) async {
      final arriving = Completer<String?>();
      receive = () => arriving.future;
      await request(tester);
      final field = find.byType(TextField);
      expect(tester.widget<TextField>(field.first).autofillHints, [
        AutofillHints.oneTimeCode,
        'smsOTPCode1',
      ]);
      await leave(tester);
      arriving.complete('012345');
      await tester.pump();
      expect(field, findsNothing);
      await action(tester, 'Unlock with biometrics');
      expect(
        tester.widgetList<TextField>(field).map((w) => w.controller!.text),
        '012345'.split(''),
      );
      expect(client.answers, ['yes']);
      await tap(tester, 'Verify sign-in');
      expect(client.answers, ['yes', '012345']);
      expect(calls.last, 'stop');
      expect(utf8.decode(stored!), isNot(contains('012345')));
    },
  );

  testWidgets(
    'manual digits advance, allow correction and survive a late SMS',
    (tester) async {
      final arriving = Completer<String?>();
      receive = () => arriving.future;
      await request(tester);
      final field = find.byType(TextField);
      Future<void> enter(int index, String value) async {
        await tester.enterText(field.at(index), value);
        await tester.pump();
      }

      await enter(0, '0');
      expect(tester.widget<TextField>(field.at(1)).focusNode!.hasFocus, isTrue);
      await enter(1, '');
      expect(tester.widget<TextField>(field.first).focusNode!.hasFocus, isTrue);
      await tester.tap(field.first);
      await enter(0, '03');
      arriving.complete('111111');
      await tester.pump();
      for (var i = 1; i < 6; i++) {
        await enter(i, '$i');
      }
      await tap(tester, 'Verify sign-in');
      expect(client.answers, ['yes', '312345']);
    },
  );

  testWidgets('approved SMS without one clear code explains manual entry', (
    tester,
  ) async {
    receive = () async => 'unrecognized';
    await request(tester);
    final hint = find.textContaining('Couldn’t identify');
    expect(hint, findsOneWidget);
    expect(client.answers, ['yes']);
    await tester.enterText(find.byType(TextField).first, '012345');
    await tester.pump();
    expect(hint, findsNothing);
    await tap(tester, 'Verify sign-in');
    expect(client.answers, ['yes', '012345']);
  });

  testWidgets('cancelling while waiting for consent discards any result', (
    tester,
  ) async {
    final arriving = Completer<String?>();
    receive = () => arriving.future;
    await request(tester);
    await tap(tester, 'Cancel');
    expect(calls.last, 'stop');
    arriving.complete('123456');
    await tester.pump();
    expect(client.answers, ['yes']);
    expect(client.closed, [1]);
  });

  testWidgets('unavailable SMS service leaves paste available', (tester) async {
    await open(tester);
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
        .setMockMethodCallHandler(sms, (call) async {
          if (call.method == 'start') {
            throw PlatformException(code: 'unavailable');
          }
          throw MissingPluginException();
        });
    client.events.addAll([
      {'prompt': 'confirm'},
      {'prompt': 'code'},
      'done',
      result(999),
    ]);
    await action(tester, 'Sign in to Fortuneo');
    await action(tester, 'Fill from SMS');
    await action(tester, 'Request one SMS');
    await tester.enterText(find.byType(TextField).last, '123456');
    await tester.pump();
    await tap(tester, 'Verify sign-in');
    expect(client.answers, ['yes', '123456']);
  });

  testWidgets('a lock during SMS setup cannot send the confirmation', (
    tester,
  ) async {
    await open(tester);
    final waiting = Completer<void>();
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
        .setMockMethodCallHandler(sms, (call) async {
          if (call.method == 'start') await waiting.future;
          return null;
        });
    client.events.add({'prompt': 'confirm'});
    await action(tester, 'Sign in to Fortuneo');
    await action(tester, 'Fill from SMS');
    await action(tester, 'Request one SMS');
    await leave(tester);
    waiting.complete();
    await tester.pumpAndSettle();
    expect(client.closed, [1]);
    expect(client.answers, isEmpty);
  });

  testWidgets(
    'a quick password manager switch returns to the draft and still saves the reading',
    (tester) async {
      resume = () async => true;
      await open(tester);
      client.events.addAll([
        {'prompt': 'customer'},
        {'prompt': 'password'},
        'done',
        result(342),
      ]);
      await action(tester, 'Sign in to Fortuneo');
      await tester.enterText(find.byType(TextField).first, 'synthetic-id');
      expect(storageCalls.last, 'input:true');
      await leave(tester);
      expect(storageCalls.last, 'resumeInput');
      expect(storageCalls, isNot(contains('unlock')));
      expect(storageCalls, isNot(contains('lock')));
      expect(client.answers, isEmpty);
      await tester.enterText(find.byType(TextField).last, 'test-entry');
      await tap(tester, 'Sign in');
      expect(client.answers, ['synthetic-id', 'test-entry']);
      expect(storageCalls, containsAllInOrder(['input:false', 'save']));
      expect(find.text('3,42\u00a0€'), findsOneWidget);
      await leave(tester);
      expect(find.text('Unlock with biometrics'), findsOneWidget);
      expect(client.closed, isEmpty);
      expect(client.pauses.last, (1, true));
      expect(storageCalls.where((name) => name == 'resumeInput'), hasLength(1));
    },
  );

  testWidgets(
    'the Google consent result is filled during a quick return with no unlock or submission',
    (tester) async {
      final arriving = Completer<String?>();
      receive = () => arriving.future;
      resume = () async {
        arriving.complete('012345');
        return true;
      };
      await request(tester);
      await leave(tester);
      expect(find.text('Unlock with biometrics'), findsNothing);
      expect(find.textContaining('Code filled.'), findsOneWidget);
      expect(
        tester
            .widgetList<TextField>(find.byType(TextField))
            .map((w) => w.controller!.text),
        '012345'.split(''),
      );
      expect(client.answers, ['yes']);
      await tap(tester, 'Verify sign-in');
      expect(client.answers, ['yes', '012345']);
    },
  );

  testWidgets(
    'a failed return check requires biometrics before another quick switch',
    (tester) async {
      await open(tester);
      client.events.add({'prompt': 'customer'});
      await action(tester, 'Sign in to Fortuneo');
      resume = () async => throw PlatformException(code: 'unavailable');
      await leave(tester);
      expect(find.byType(TextField), findsNothing);
      expect(storageCalls.last, 'lock');
      await action(tester, 'Unlock with biometrics');
      expect(storageCalls.last, 'input:true');
      resume = () async => true;
      await leave(tester);
      expect(find.byType(TextField), findsNWidgets(2));
      await tap(tester, 'Cancel');
      expect(client.closed, [1]);
    },
  );

  testWidgets('a late return cannot reopen an expired sign-in', (tester) async {
    final response = Completer<bool>();
    resume = () => response.future;
    await open(tester);
    client.events.add({'prompt': 'customer'});
    await action(tester, 'Sign in to Fortuneo');
    await leave(tester);
    expect(find.byType(TextField), findsNothing);
    await tester.pump(const Duration(minutes: 5));
    response.complete(true);
    await tester.pumpAndSettle();
    expect(find.byType(TextField), findsNothing);
    expect(find.text('Unlock with biometrics'), findsOneWidget);
    expect(client.closed, [1]);
  });

  testWidgets(
    'a day later unlock shows a saved copy and only refresh contacts the bank',
    (tester) async {
      await open(tester);
      client.events.addAll([
        'done',
        result(524),
        result(801),
        error('sign_in_required'),
      ]);
      await tap(tester, 'Sign in to Fortuneo');
      expect(find.textContaining('Signed in'), findsOneWidget);
      await leave(tester);
      await tester.pump(const Duration(days: 1));
      expect(client.closed, isEmpty);
      expect(find.text('5,24\u00a0€'), findsNothing);
      await tap(tester, 'Unlock with biometrics');
      await tap(tester, 'Fortuneo');
      expect(find.textContaining('Saved copy from'), findsOneWidget);
      expect(client.requests, [false, true]);
      await tap(tester, 'Refresh');
      expect(find.text('8,01\u00a0€'), findsOneWidget);
      expect(client.starts, 1);
      expect(client.pauses.last, (1, false));
      await tap(tester, 'Refresh');
      expect(client.closed, [1]);
      expect(find.text('8,01\u00a0€'), findsOneWidget);
      expect(find.text('Sign in to Fortuneo'), findsOneWidget);
    },
  );

  testWidgets(
    'erase forgets a paused session and sign-out keeps only the snapshot',
    (tester) async {
      await open(tester);
      client.events.addAll(['done', result(12), 'done', result(13)]);
      await tap(tester, 'Sign in to Fortuneo');
      await tap(tester, 'Sign out');
      expect(client.closed, [1]);
      expect(find.text('0,12\u00a0€'), findsOneWidget);
      await tap(tester, 'Sign in to Fortuneo');
      await tap(tester, 'Lock');
      expect(client.closed, [1]);
      await tap(tester, 'Delete saved data');
      await tap(tester, 'Delete');
      expect(client.closed, [1, 2]);
      expect(stored, isNull);
    },
  );

  testWidgets(
    'a paused refresh must finish before the next request can start',
    (tester) async {
      final pending = Completer<Object>();
      client.events.addAll(['done', pending.future, result(456)]);
      final reader = FortuneoReader(client);
      await reader.connect('fortuneo');
      final first = reader.refresh('fortuneo');
      reader.pause();
      await expectLater(reader.refresh('fortuneo'), throwsA(isA<Problem>()));
      pending.complete(result(123));
      await expectLater(first, throwsA(isA<Problem>()));
      expect(reader.lastReadAt, isNull);
      expect((await reader.refresh('fortuneo')).balanceMinor, 456);
      await reader.disconnect('fortuneo');
      await expectLater(reader.refresh('fortuneo'), throwsA(isA<Problem>()));
    },
  );

  testWidgets(
    'portfolio switching and month filters work offline and after restart',
    (tester) async {
      final primary = reading(
        balance: 105,
        cardsOnly: true,
        rows: [
          for (var i = 0; i < 50; i++)
            Transaction(
              amountMinor: -101,
              label: 'Card $i',
              paid: DateTime(2026, 12, 14),
            ),
          Transaction(
            amountMinor: -102,
            label: 'Newer',
            paid: DateTime(2026, 12, 12),
          ),
          Transaction(
            amountMinor: 230,
            label: 'Earlier',
            paid: DateTime(2026, 3, 10),
          ),
        ],
      ).toJson();
      primary['others'] = [
        {...reading(balance: 275, rows: []).toJson(), 'product': 'savings'},
        {
          ...reading(balance: 317, rows: []).toJson(),
          'product': 'mortgage',
          'history': 'balance_only',
        },
        {...reading(balance: 180, rows: []).toJson(), 'product': 'savings'},
      ];
      await open(tester);
      client.events.addAll([
        'done',
        jsonDecode(jsonEncode({'reading': primary})) as Object,
      ]);
      await tap(tester, 'Sign in to Fortuneo');
      expect(find.textContaining('cash withdrawals only'), findsOneWidget);
      await tap(tester, 'All months');
      await tap(tester, 'March 2026');
      expect(find.textContaining('cash withdrawals only'), findsOneWidget);
      expect(find.text('Card 0'), findsNothing);
      expect(find.text('Earlier'), findsOneWidget);
      await tap(tester, 'March 2026');
      await tap(tester, 'All months');
      expect(find.text('Card 0'), findsOneWidget);
      await tap(tester, 'Current account · 1/4');
      await tap(tester, 'Savings account 2');
      expect(find.text('1,80\u00a0€'), findsOneWidget);
      await tap(tester, 'Cards');
      expect(find.textContaining('Select a current account'), findsOneWidget);
      expect(client.queries, isEmpty);
      await tester.pageBack();
      await tester.pumpAndSettle();
      expect(find.text('Earlier'), findsNothing);
      await tester.pumpWidget(const SizedBox());
      await open(tester);
      await tap(tester, 'Current account · 1/4');
      await tap(tester, 'Mortgage outstanding');
      expect(find.text('3,17\u00a0€'), findsOneWidget);
      expect(find.text('Balance only'), findsOneWidget);
      expect(find.textContaining('Activity is unavailable'), findsOneWidget);
      expect(client.starts, 1);
      expect(client.requests, [false, true]);
    },
  );

  test(
    'balance-only products keep their labels across encrypted snapshot encoding',
    () {
      for (final (product, label) in [
        ('life_insurance', 'Life insurance'),
        ('external', 'External account'),
        ('retirement', 'Retirement savings'),
        ('share_savings', 'Share savings plan'),
        ('securities', 'Securities'),
        ('cash', 'Cash account'),
        ('external_investment', 'External investment'),
        ('unknown', 'Account'),
      ]) {
        final data = {
          ...reading(rows: []).toJson(),
          'product': product,
          'history': 'balance_only',
        };
        final restored = Reading.fromJson(Reading.fromJson(data).toJson());
        expect(restored.productName, label);
        expect(restored.balanceOnly, isTrue);
      }
      expect(
        Reading.fromJson(
          reading(rows: []).toJson()..remove('product'),
        ).productName,
        'Current account',
      );
    },
  );

  testWidgets(
    'detaching releases the native session even while the screen is locked',
    (tester) async {
      await open(tester);
      client.events.addAll(['done', result(404)]);
      await tap(tester, 'Sign in to Fortuneo');
      await tap(tester, 'Lock');
      tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.detached);
      await tester.pump();
      expect(client.closed, [1]);
      tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
      await tester.pumpAndSettle();
      expect(find.text('Unlock with biometrics'), findsOneWidget);
    },
  );

  testWidgets('enrollment is required before sign-in', (tester) async {
    enrolled = false;
    await tester.pumpWidget(
      HoardlingApp(storage: channel, banks: [FortuneoReader(client)]),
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
      expect(find.text('1\u202f234,56\u00a0€'), findsOneWidget);
      await tap(tester, 'Refresh');
      expect(client.closed, isEmpty);
      expect(find.textContaining('Synthetic failure'), findsOneWidget);
      expect(utf8.decode(stored!), saved);
      await tap(tester, 'Refresh');
      expect(find.text('9,99\u00a0€'), findsOneWidget);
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
      expect(find.text('9,99\u00a0€'), findsOneWidget);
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
      expect(client.closed, [1]);
      expect(client.pauses.last, (2, true));
      late.complete(result(100));
      await tap(tester, 'Unlock with biometrics');
      expect(utf8.decode(stored!), '{}');
      expect(find.text('1,00\u00a0€'), findsNothing);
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
      await tap(tester, 'Sign out');
      await tap(tester, 'Sign in to Fortuneo');
      expect(find.textContaining('Previous sign-in'), findsOneWidget);
      expect(find.text('4,52\u00a0€'), findsOneWidget);
      expect(utf8.decode(stored!), first);
      await tap(tester, 'Refresh');
      expect(client.starts, 2);
      expect(find.textContaining('Previous sign-in'), findsNothing);
      expect(find.text('1,98\u00a0€'), findsOneWidget);
      expect(find.text('4,52\u00a0€'), findsNothing);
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
      expect(find.text('1,02\u00a0€'), findsOneWidget);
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
      expect(find.text('7,77\u00a0€'), findsNothing);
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
      expect(find.text('7,77\u00a0€'), findsOneWidget);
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
      for (final query in const [
        DirectoryQuery(),
        LimitQuery(1, 0, 0),
        CardQuery(0),
        ReportQuery(ReportKind.cards, 0),
        ActionQuery({'op': 'open', 'page': 'inbox'}),
      ]) {
        expect(await native.service(0, query), contains('error'));
      }
      native.pause(0, true);
      native.close(0);
    },
  );
}
