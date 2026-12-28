class AccountChoice {
  const AccountChoice({required this.id, required this.name});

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
    this.product = 'current',
    this.balanceOnly = false,
    this.others = const [],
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
      balanceOnly = json['history'] == 'balance_only',
      product = json['product'] as String? ?? 'current',
      others = [
        for (final item in json['others'] as List<Object?>? ?? const [])
          Reading.fromJson(item! as Map<String, Object?>),
      ],
      transactions = [
        for (final row in json['transactions']! as List<Object?>)
          Transaction.fromJson(row! as Map<String, Object?>),
      ];

  final DateTime receivedAt;
  final String currency;
  final int minorDigits;
  final int balanceMinor;
  final bool cardsAndAtmsOnly;
  final bool balanceOnly;
  final String product;
  final List<Reading> others;

  String get productName => switch (product) {
    'current' => 'Current account',
    'savings' => 'Savings account',
    'external' => 'External account',
    'life_insurance' => 'Life insurance',
    'retirement' => 'Retirement savings',
    'share_savings' => 'Share savings plan',
    'securities' => 'Securities',
    'cash' => 'Cash account',
    'mortgage' => 'Mortgage outstanding',
    'external_investment' => 'External investment',
    _ => 'Account',
  };
  final List<Transaction> transactions;

  Map<String, Object?> toJson() => {
    'received_at_ms': receivedAt.millisecondsSinceEpoch,
    'currency': currency,
    'minor_digits': minorDigits,
    'balance_minor': balanceMinor,
    'history': balanceOnly
        ? 'balance_only'
        : cardsAndAtmsOnly
        ? 'cards_and_atms'
        : 'returned_activity',
    'product': product,
    if (others.isNotEmpty) 'others': others,
    'transactions': transactions,
  };
}

class Transaction {
  const Transaction({
    required this.amountMinor,
    required this.label,
    this.hasDetails = false,
    this.originalLabel,
    this.simplifiedLabel,
    this.cardWarning,
    this.pending,
    this.category,
    this.kind,
    this.paid,
    this.booked,
    this.accounted,
    this.valued,
  });

  Transaction.fromJson(Map<String, Object?> json)
    : amountMinor = json['amount_minor']! as int,
      label = json['label']! as String,
      hasDetails = json['has_details'] == true,
      originalLabel = json['original_label'] as String?,
      simplifiedLabel = json['simplified_label'] as String?,
      cardWarning = switch (json['card_warning']) {
        [final String title, final String message] => (title, message),
        _ => null,
      },
      pending = json['pending'] as bool?,
      category = json['category'] as String?,
      kind = json['kind'] as String?,
      paid = _day(json['transaction']),
      booked = _day(json['booking']),
      accounted = _day(json['accounting']),
      valued = _day(json['value']);

  final int amountMinor;
  final String label;
  final bool hasDetails;
  final String? originalLabel;
  final String? simplifiedLabel;
  final (String, String)? cardWarning;
  final bool? pending;
  final String? category;
  final String? kind;
  final DateTime? paid;
  final DateTime? booked;
  final DateTime? accounted;
  final DateTime? valued;

  Map<String, Object?> toJson() => {
    'amount_minor': amountMinor,
    'label': label,
    'pending': ?pending,
    'category': ?category,
    'kind': ?kind,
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
