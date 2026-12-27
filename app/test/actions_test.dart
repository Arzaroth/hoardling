import 'package:flutter_test/flutter_test.dart';
import 'package:hoardling/src/actions/demo_bank.dart';

void main() {
  late DemoBank bank;
  late DateTime clock;
  const recipients = DemoBank.directory;
  final river = recipients.first;
  final cedar = recipients[2];
  final start = DateTime.utc(2027, 1, 1);
  final tomorrow = DateTime.utc(2027, 1, 2);
  setUp(() {
    clock = start;
    bank = DemoBank(clock: () => clock);
  });

  Receipt confirm(Review review) => bank.approve(review, Response.success)!;
  Transfer pay({
    String from = 'Joint',
    int cents = 1234,
    Person? person,
    DateTime? day,
    Frequency timing = Frequency.now,
    DateTime? end,
    String note = 'Demo',
  }) => Transfer(
    from,
    person ?? river,
    cents,
    note,
    timing,
    day ?? bank.day,
    end: end,
  );

  test(
    'parse euros without rounding or accepting signs, exponents or excess digits',
    () {
      expect(amount(' 9,5 '), 950);
      expect(amount('0.01'), 1);
      expect(amount('5'), 500);
      for (final s in [
        '1.111',
        '-2',
        '0',
        '0,00',
        '12e6',
        '1 4',
        '12.',
        '99999999',
      ]) {
        expect(() => amount(s), throwsA(isA<String>()));
      }
    },
  );

  test(
    'approve one immutable review once, including rejection, replacement, cancellation and expiry',
    () {
      final t = pay(timing: Frequency.instant);
      final old = bank.transfer(t);
      expect(old.details, contains(river.iban));
      final changed = bank.transfer(pay(from: 'Everyday'));
      expect(() => confirm(old), throwsA(isA<String>()));
      expect(bank.approve(changed, Response.refused)!.status, 'Declined');
      expect(bank.accounts['Everyday'], 245030);
      final cancelled = bank.transfer(t);
      bank.abandon();
      expect(() => confirm(cancelled), throwsA(isA<String>()));
      final expired = bank.transfer(t);
      clock = clock.add(const Duration(minutes: 2));
      expect(() => confirm(expired), throwsA(isA<String>()));
      final once = bank.transfer(t);
      expect(confirm(once).status, 'Confirmed');
      expect(() => confirm(once), throwsA(isA<String>()));
      expect(bank.accounts['Joint'], 85000 - 1234);
      expect(bank.activity, hasLength(2));
    },
  );

  test(
    'lost reply freezes all actions until status reconciliation without replay',
    () {
      final review = bank.transfer(pay());
      expect(bank.approve(review, Response.lost), isNull);
      expect(bank.uncertain, isTrue);
      expect(bank.activity, isEmpty);
      expect(bank.nextDay, throwsA(isA<String>()));
      expect(() => bank.transfer(pay()), throwsA(isA<String>()));
      expect(() => confirm(review), throwsA(isA<String>()));
      final found = bank.checkStatus();
      expect(found, bank.activity.single);
      expect(bank.accounts['Joint'], 83766);
      expect(bank.uncertain, isFalse);
    },
  );

  test(
    'restrict recipients to the demo directory and enforce activation and linked orders',
    () {
      expect(
        () => bank.beneficiary(null, (name: river.name, iban: cedar.iban)),
        throwsA(isA<String>()),
      );
      expect(() => bank.beneficiary(null, river), throwsA(isA<String>()));
      expect(() => bank.beneficiary(null, null), throwsA(isA<String>()));
      expect(() => bank.beneficiary(cedar, null), throwsA(isA<String>()));
      confirm(bank.beneficiary(null, cedar));
      expect(bank.people[cedar], tomorrow);
      expect(() => bank.transfer(pay(person: cedar)), throwsA(isA<String>()));
      bank.nextDay();
      confirm(bank.beneficiary(cedar, recipients.last));
      expect(bank.people.containsKey(cedar), isFalse);
      confirm(bank.beneficiary(recipients.last, null));
      confirm(
        bank.transfer(
          pay(day: DateTime.utc(2027, 1, 5), timing: Frequency.once),
        ),
      );
      expect(() => bank.beneficiary(river, null), throwsA(isA<String>()));
    },
  );

  test('invalid transfer terms never create a debit', () {
    for (final t in [
      pay(from: 'Unknown'),
      pay(cents: 85001),
      pay(cents: 0),
      pay(note: 'x\n'),
      pay(timing: Frequency.once),
      pay(day: tomorrow),
      pay(end: start),
      pay(day: tomorrow, timing: Frequency.weekly, end: start),
    ]) {
      expect(() => bank.transfer(t), throwsA(isA<String>()));
    }
    expect(bank.accounts['Joint'], 85000);
  });

  test(
    'editing, skipping an occurrence and cancelling the entire series are separate approvals',
    () {
      final once = pay(day: tomorrow, timing: Frequency.once);
      confirm(bank.transfer(once));
      final id = bank.orders.keys.single;
      expect(() => bank.cancel(id, skip: true), throwsA(isA<String>()));
      expect(() => bank.transfer(pay(), edit: id), throwsA(isA<String>()));
      final weekly = pay(
        day: tomorrow,
        timing: Frequency.weekly,
        end: DateTime.utc(2027, 1, 16),
      );
      final review = bank.transfer(weekly, edit: id);
      expect(review.details, contains('Previous'));
      confirm(review);
      confirm(bank.cancel(id, skip: true));
      expect(bank.orders[id]!.due, DateTime.utc(2027, 1, 9));
      confirm(bank.cancel(id));
      expect(bank.orders, isEmpty);
      expect(bank.accounts['Joint'], 85000);
    },
  );

  test(
    'bank days, cutoff, execution during approval and insufficient funds',
    () {
      expect(bank.execution(start), DateTime.utc(2027, 1, 4));
      expect(
        bank.execution(DateTime.utc(2026, 12, 25)),
        DateTime.utc(2026, 12, 28),
      );
      confirm(
        bank.transfer(pay(day: tomorrow, timing: Frequency.once, cents: 70000)),
      );
      final id = bank.orders.keys.single;
      final stale = bank.cancel(id);
      bank.nextDay();
      expect(() => bank.cancel(id), throwsA(isA<String>()));
      confirm(bank.transfer(pay(cents: 60000)));
      bank.nextDay();
      bank.nextDay();
      expect(() => confirm(stale), throwsA(isA<String>()));
      expect(bank.orders, isEmpty);
      expect(bank.activity.first.status, 'Insufficient funds');
      expect(bank.accounts['Joint'], 25000);
      final next = bank.day.add(const Duration(days: 1));
      confirm(
        bank.transfer(pay(day: next, timing: Frequency.weekly, end: next)),
      );
      bank.nextDay();
      expect(bank.orders, isEmpty);
      expect(bank.activity.first.status, 'Executed');
      expect(bank.accounts['Joint'], 23766);
    },
  );

  test(
    'month-end schedules retain their original anchor after a shorter month',
    () {
      final order = pay(
        day: DateTime.utc(2028, 1, 31),
        timing: Frequency.monthly,
      );
      expect(order.next!.due, DateTime.utc(2028, 2, 29));
      expect(order.next!.next!.due, DateTime.utc(2028, 3, 31));
    },
  );

  test(
    'virtual card eligibility, stale settings, unknown issuance, expiry and cancellation',
    () {
      final card = bank.cards.keys.first;
      final other = bank.cards.keys.last;
      Review change({bool locked = false, int limit = 150000}) =>
          bank.settings(card, locked: locked, online: true, limit: limit);
      expect(() => change(limit: 0), throwsA(isA<String>()));
      expect(() => change(), throwsA(isA<String>()));
      expect(() => bank.issue(other, 300, 1), throwsA(isA<String>()));
      final stale = change(limit: 5000);
      confirm(change(locked: true));
      expect(() => confirm(stale), throwsA(isA<String>()));
      expect(bank.canIssue(card), isFalse);
      expect(bank.cards[other]!.locked, isFalse);
      confirm(change(limit: 5000));
      expect(() => bank.issue(card, 5001, 1), throwsA(isA<String>()));
      expect(() => bank.issue(card, 100, 31), throwsA(isA<String>()));
      expect(bank.approve(bank.issue(card, 5000, 1), Response.lost), isNull);
      bank.checkStatus();
      final first = bank.virtual.keys.single;
      bank.nextDay();
      expect(bank.active(first), isFalse);
      expect(() => bank.revoke(first), throwsA(isA<String>()));
      confirm(bank.issue(card, 100, 30));
      confirm(bank.revoke(bank.virtual.keys.last));
      expect(bank.virtual.keys.single, first);
    },
  );
}
