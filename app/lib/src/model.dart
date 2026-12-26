class AccountChoice {
  const AccountChoice({required this.id, required this.name});

  AccountChoice.fromJson(Map<String, Object?> json)
    : id = json['id']! as String,
      name = json['name']! as String;

  final String id;
  final String name;
}

enum ProblemKind { signInRequired, accountChanged, unavailable, stopped }

class Problem implements Exception {
  const Problem(this.kind, this.message);

  Problem.fromJson(Map<String, Object?> json)
    : kind = switch (json['kind']) {
        'sign_in_required' => ProblemKind.signInRequired,
        'account_changed' => ProblemKind.accountChanged,
        'unavailable' => ProblemKind.unavailable,
        _ => ProblemKind.stopped,
      },
      message = json['message']! as String;

  final ProblemKind kind;
  final String message;

  bool get needsConnection => kind != ProblemKind.unavailable;
}

class Reading {
  const Reading({
    required this.receivedAt,
    required this.currency,
    required this.minorDigits,
    required this.balanceMinor,
    required this.cardsAndAtmsOnly,
    required this.transactions,
  });

  Reading.fromJson(Map<String, Object?> json)
    : receivedAt = DateTime.fromMillisecondsSinceEpoch(
        json['received_at_ms']! as int,
      ),
      currency = json['currency']! as String,
      minorDigits = json['minor_digits']! as int,
      balanceMinor = json['balance_minor']! as int,
      cardsAndAtmsOnly = json['history'] == 'cards_and_atms',
      transactions = [
        for (final row in json['transactions']! as List<Object?>)
          Transaction.fromJson(row! as Map<String, Object?>),
      ];

  final DateTime receivedAt;
  final String currency;
  final int minorDigits;
  final int balanceMinor;
  final bool cardsAndAtmsOnly;
  final List<Transaction> transactions;

  Map<String, Object?> toJson() => {
    'received_at_ms': receivedAt.millisecondsSinceEpoch,
    'currency': currency,
    'minor_digits': minorDigits,
    'balance_minor': balanceMinor,
    'history': cardsAndAtmsOnly ? 'cards_and_atms' : 'returned_activity',
    'transactions': transactions,
  };
}

class Transaction {
  const Transaction({
    required this.amountMinor,
    required this.label,
    this.paid,
    this.booked,
    this.accounted,
    this.valued,
  });

  Transaction.fromJson(Map<String, Object?> json)
    : amountMinor = json['amount_minor']! as int,
      label = json['label']! as String,
      paid = _day(json['transaction']),
      booked = _day(json['booking']),
      accounted = _day(json['accounting']),
      valued = _day(json['value']);

  final int amountMinor;
  final String label;
  final DateTime? paid;
  final DateTime? booked;
  final DateTime? accounted;
  final DateTime? valued;

  Map<String, Object?> toJson() => {
    'amount_minor': amountMinor,
    'label': label,
    'transaction': paid?.toIso8601String(),
    'booking': booked?.toIso8601String(),
    'accounting': accounted?.toIso8601String(),
    'value': valued?.toIso8601String(),
  };

  DateTime? get day => paid ?? booked ?? accounted ?? valued;
}

// An ISO value names the bank's own calendar day, so its offset is ignored.
DateTime? _day(Object? value) => switch (value) {
  final int millis => _midnight(DateTime.fromMillisecondsSinceEpoch(millis)),
  final String iso when iso.length >= 10 => DateTime.tryParse(
    iso.substring(0, 10),
  ),
  _ => null,
};

DateTime _midnight(DateTime time) => DateTime(time.year, time.month, time.day);
