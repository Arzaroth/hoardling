import 'package:intl/intl.dart';

import '../format.dart';

String euros(int cents) => money(cents, 'EUR', 2);
String date(DateTime day) => DateFormat('dd MMM yyyy').format(day);

int amount(String input) {
  final text = input.trim().replaceAll(',', '.');
  if (!RegExp(r'^\d{1,7}(\.\d{1,2})?$').hasMatch(text)) {
    throw 'Enter euros with up to two decimals.';
  }
  final parts = text.split('.');
  final cents =
      int.parse(parts.first) * 100 +
      (parts.length == 1 ? 0 : int.parse(parts.last.padRight(2, '0')));
  if (cents == 0) throw 'Enter an amount above zero.';
  return cents;
}

enum Frequency {
  now('Now'),
  instant('Instant'),
  once('Once'),
  weekly('Weekly'),
  monthly('Monthly');

  const Frequency(this.label);
  final String label;
  bool get scheduled => index >= once.index;
  bool get repeats => this == weekly || this == monthly;
}

typedef Person = ({String name, String iban});
typedef CardState = ({
  String account,
  int limit,
  bool locked,
  bool online,
  bool virtual,
});
typedef Virtual = ({String source, int limit, DateTime expiry});
typedef Receipt = ({int id, String title, String status, DateTime day});

class Transfer {
  const Transfer(
    this.from,
    this.to,
    this.cents,
    this.reference,
    this.frequency,
    this.start, {
    this.end,
    this.occurrence = 0,
  });
  final String from;
  final Person to;
  final int cents;
  final String reference;
  final Frequency frequency;
  final DateTime start;
  final DateTime? end;
  final int occurrence;

  DateTime get due {
    if (frequency != Frequency.monthly) {
      return start.add(Duration(days: occurrence * 7));
    }
    final month = start.month + occurrence;
    final last = DateTime.utc(start.year, month + 1, 0).day;
    return DateTime.utc(start.year, month, start.day.clamp(1, last));
  }

  Transfer? get next {
    if (!frequency.repeats) return null;
    final next = Transfer(
      from,
      to,
      cents,
      reference,
      frequency,
      start,
      end: end,
      occurrence: occurrence + 1,
    );
    return end != null && next.due.isAfter(end!) ? null : next;
  }
}

enum Response { success, refused, lost }

class Review {
  Review._(this.title, this.details, this._apply);
  final String title;
  final String details;
  final void Function() _apply;
}

class DemoBank {
  DemoBank({DateTime? today, DateTime Function()? clock})
    : _clock = clock ?? DateTime.now {
    final local = today ?? _clock();
    _day = DateTime.utc(local.year, local.month, local.day);
    for (final person in directory.take(2)) {
      _people[person] = day;
    }
  }

  static const directory = [
    (name: 'River Demo', iban: 'DE09 0000 0000 0000 0000 01'),
    (name: 'Maple Demo', iban: 'DE79 0000 0000 0000 0000 02'),
    (name: 'Cedar Demo', iban: 'DE52 0000 0000 0000 0000 03'),
    (name: 'Lake Demo', iban: 'DE25 0000 0000 0000 0000 04'),
  ];
  final DateTime Function() _clock;
  late DateTime _day;
  DateTime get day => _day;
  final _people = <Person, DateTime>{};
  final _accounts = {'Everyday': 245030, 'Joint': 85000};
  final _orders = <int, Transfer>{};
  final _cards = <String, CardState>{
    '•••• 4082': (
      account: 'Everyday',
      limit: 150000,
      locked: false,
      online: true,
      virtual: true,
    ),
    '•••• 9153': (
      account: 'Everyday',
      limit: 50000,
      locked: false,
      online: false,
      virtual: false,
    ),
  };
  final _virtual = <int, Virtual>{};
  final _activity = <Receipt>[];
  int _serial = 0;
  Review? _pending;
  late DateTime _deadline;
  Receipt? _unknown;

  Map<Person, DateTime> get people => Map.unmodifiable(_people);
  Map<String, int> get accounts => Map.unmodifiable(_accounts);
  Map<int, Transfer> get orders => Map.unmodifiable(_orders);
  Map<String, CardState> get cards => Map.unmodifiable(_cards);
  Map<int, Virtual> get virtual => Map.unmodifiable(_virtual);
  List<Receipt> get activity =>
      List.unmodifiable(_activity.where((r) => r != _unknown));
  bool get uncertain => _unknown != null;
  bool eligible(Person p) =>
      _people.containsKey(p) && !_people[p]!.isAfter(day);
  void abandon() => _pending = null;

  Review _review(String title, String details, void Function() apply) {
    if (uncertain) throw 'Check the previous result first.';
    _deadline = _clock().add(const Duration(minutes: 2));
    return _pending = Review._(title, details, apply);
  }

  Receipt _record(String title, String status) {
    final receipt = (id: ++_serial, title: title, status: status, day: day);
    _activity.insert(0, receipt);
    return receipt;
  }

  Receipt? approve(Review review, Response response) {
    if (_pending != review || !_clock().isBefore(_deadline)) {
      throw 'Review expired. Check the details again.';
    }
    abandon();
    if (response == Response.refused) return _record(review.title, 'Declined');
    review._apply();
    final receipt = _record(review.title, 'Confirmed');
    if (response == Response.lost) {
      _unknown = receipt;
      return null;
    }
    return receipt;
  }

  Receipt checkStatus() {
    final result = _unknown!;
    _unknown = null;
    return result;
  }

  Review beneficiary(Person? old, Person? person) {
    if (old != null) {
      if (!_people.containsKey(old)) throw 'Beneficiary changed.';
      if (_orders.values.any((o) => o.to == old)) {
        throw 'Change or cancel linked transfers first.';
      }
    }
    final activation = day.add(const Duration(days: 1));
    if (person != null) {
      if (!directory.contains(person)) throw 'Name and demo IBAN must match.';
      if (_people.containsKey(person)) throw 'Beneficiary already saved.';
    } else if (old == null) {
      throw 'Select a beneficiary.';
    }
    return _review(
      person == null
          ? 'Remove ${old!.name}'
          : old == null
          ? 'Add ${person.name}'
          : 'Replace ${old.name} with ${person.name}',
      [
        if (old != null) 'Current · ${old.name}\n${old.iban}',
        if (person != null)
          '${person.name}\n${person.iban}\nActive on ${date(activation)}',
      ].join('\n\n'),
      () {
        _people.remove(old);
        if (person != null) _people[person] = activation;
      },
    );
  }

  DateTime execution(DateTime due) {
    var result = due;
    while (result.weekday >= 6 ||
        (result.month == 1 && result.day == 1) ||
        (result.month == 12 && result.day == 25)) {
      result = result.add(const Duration(days: 1));
    }
    return result;
  }

  void _charge(Transfer t) => _accounts[t.from] = _accounts[t.from]! - t.cents;
  String _summary(Transfer t) => '${euros(t.cents)} to ${t.to.name}';

  String describe(Transfer t) => [
    '${t.from} → ${t.to.name}\n${t.to.iban}',
    '${t.frequency.label} · ${date(t.due)}',
    if (t.frequency.scheduled)
      'Next debit ${date(execution(t.due))}\nChanges close on ${date(t.due)}',
    if (t.end != null) 'Through ${date(t.end!)}',
    if (t.reference.isNotEmpty) t.reference,
    'Fees ${euros(0)} · Total ${euros(t.cents)}',
  ].join('\n');

  Transfer _editable(int id) {
    final t = _orders[id];
    if (t == null || !t.due.isAfter(day)) throw 'Order closed for changes.';
    return t;
  }

  Review transfer(Transfer t, {int? edit}) {
    final old = edit == null ? null : _editable(edit);
    if (!eligible(t.to)) throw 'Choose an active beneficiary.';
    if (!_accounts.containsKey(t.from)) throw 'Choose a debit account.';
    if (t.cents <= 0 || t.cents > _accounts[t.from]!) {
      throw 'Check the amount and available funds.';
    }
    if (t.reference.length > 70 || t.reference.contains(RegExp(r'[\r\n]'))) {
      throw 'Invalid reference.';
    }
    if (t.frequency.scheduled) {
      if (!t.due.isAfter(day)) throw 'Choose a future date.';
    } else if (old != null || t.due != day) {
      throw 'Check the execution date.';
    }
    if (t.end != null && (!t.frequency.repeats || t.end!.isBefore(t.due))) {
      throw 'Check the final date.';
    }
    final verb = old != null
        ? 'Change'
        : t.frequency.scheduled
        ? 'Schedule'
        : 'Send';
    return _review(
      '$verb ${_summary(t)}',
      [
        if (old != null) 'Previous\n${describe(old)}',
        describe(t),
      ].join('\n\nNew\n'),
      () {
        if (t.frequency.scheduled) {
          _orders[edit ?? ++_serial] = t;
        } else {
          _charge(t);
        }
      },
    );
  }

  void _advance(int id, Transfer t) {
    _orders.remove(id);
    if (t.next case final next?) _orders[id] = next;
  }

  Review cancel(int id, {bool skip = false}) {
    final t = _editable(id);
    if (skip && t.next == null) throw 'No later occurrence.';
    return _review(
      '${skip ? "Skip next" : "Cancel"} · ${_summary(t)}',
      '${describe(t)}\n${skip ? "Resumes ${date(execution(t.next!.due))}" : "All remaining payments stop."}',
      () {
        if (skip) {
          _advance(id, t);
        } else {
          _orders.remove(id);
        }
      },
    );
  }

  void nextDay() {
    if (uncertain) throw 'Check the previous result first.';
    abandon();
    _day = day.add(const Duration(days: 1));
    for (final MapEntry(key: id, value: t) in orders.entries) {
      if (execution(t.due).isAfter(day)) continue;
      final enough = t.cents <= _accounts[t.from]!;
      if (enough) _charge(t);
      _record(_summary(t), enough ? 'Executed' : 'Insufficient funds');
      _advance(id, t);
    }
  }

  Review settings(
    String id, {
    required bool locked,
    required bool online,
    required int limit,
  }) {
    final old = _cards[id]!;
    if (limit < 100 || limit > 500000) {
      throw 'Choose a limit from €1 to €5,000.';
    }
    final updated = (
      account: old.account,
      limit: limit,
      locked: locked,
      online: online,
      virtual: old.virtual,
    );
    if (old == updated) throw 'Change a setting first.';
    String state(CardState c) =>
        '${c.locked ? "Locked" : "Unlocked"} · Online ${c.online ? "on" : "off"} · ${euros(c.limit)}';
    return _review(
      'Settings · $id',
      '${old.account}\n${state(old)}\n→ ${state(updated)}',
      () => _cards[id] = updated,
    );
  }

  bool canIssue(String id) {
    final card = _cards[id]!;
    return card.virtual && card.online && !card.locked;
  }

  Review issue(String id, int limit, int days) {
    if (!canIssue(id)) throw 'Virtual cards unavailable.';
    if (limit <= 0 || limit > _cards[id]!.limit || days < 1 || days > 30) {
      throw 'Check the amount and validity.';
    }
    final expiry = day.add(Duration(days: days));
    return _review(
      'Issue virtual card · ${euros(limit)}',
      '$id · Single use\nExpires ${date(expiry)}',
      () {
        _virtual[++_serial] = (source: id, limit: limit, expiry: expiry);
      },
    );
  }

  bool active(int id) => _virtual[id]?.expiry.isAfter(day) ?? false;

  Review revoke(int id) {
    if (!active(id)) throw 'Card is no longer active.';
    final card = _virtual[id]!;
    return _review(
      'Revoke virtual card #$id',
      '${card.source} · ${euros(card.limit)}\nExpires ${date(card.expiry)}',
      () => _virtual.remove(id),
    );
  }
}
