import 'package:flutter_test/flutter_test.dart';
import 'package:hoardling/src/format.dart';
import 'package:hoardling/src/model.dart';

void main() {
  test('money follows the currency scale and sign', () {
    expect(money(-5, 'EUR', 2), '\u22120,05\u00a0€');
    expect(money(1234567, 'JPY', 0), '1\u202f234\u202f567\u00a0¥');
    expect(money(0, 'EUR', 2, sign: true), '0,00\u00a0€');
    expect(money(12, 'EUR', 2, sign: true), '+0,12\u00a0€');
  });

  test('days are named relative to now', () {
    final now = DateTime(2026, 3, 30, 0, 10);
    expect(dayName(DateTime(2026, 3, 30), now), 'Today');
    expect(dayName(DateTime(2026, 3, 29), now), 'Yesterday');
    expect(dayName(DateTime(2026, 3, 28), now), 'Saturday 28 March');
    expect(dayName(DateTime(2025, 12, 1), now), '1 December 2025');
    expect(dayName(null, now), 'No date given');
    expect(readAt(DateTime(2026, 3, 29, 7, 5), now), 'yesterday at 07:05');
    expect(readAt(DateTime(2026, 3, 1, 7, 5), now), 'Sunday 1 March at 07:05');
  });

  test('dates keep the day the bank gave', () {
    DateTime? day(Object? value) => Transaction.fromJson({
      'amount_minor': 1,
      'label': 'x',
      'booking': value,
    }).day;
    expect(day('2026-12-01T23:30:00-05:00'), DateTime(2026, 12));
    expect(day('2026-12-01'), DateTime(2026, 12));
    final time = DateTime(2026, 12, 1, 18);
    expect(day(time.millisecondsSinceEpoch), DateTime(2026, 12));
    expect(day('soon'), isNull);
    expect(day(null), isNull);
  });

  test('every wire problem maps to a kind', () {
    ProblemKind kind(String wire) =>
        Problem.fromJson({'kind': wire, 'message': ''}).kind;
    expect(kind('account_changed'), ProblemKind.accountChanged);
    expect(kind('unavailable'), ProblemKind.unavailable);
    expect(kind('something new'), ProblemKind.stopped);
  });
}
