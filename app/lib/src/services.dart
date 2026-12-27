import 'package:intl/intl.dart';

sealed class ServiceQuery {
  const ServiceQuery();
}

class ActionQuery extends ServiceQuery {
  const ActionQuery(this.request);
  final Json request;
}

class DirectoryQuery extends ServiceQuery {
  const DirectoryQuery();
}

class LimitQuery extends ServiceQuery {
  const LimitQuery(this.version, this.source, this.target);
  final int version;
  final int source;
  final int target;
}

class CardQuery extends ServiceQuery {
  const CardQuery(this.account);
  final int account;
}

enum ReportKind {
  cards,
  virtualCards,
  virtualActivity,
  alerts,
  forecast,
  accounts,
  messages,
  requests,
}

class ReportQuery extends ServiceQuery {
  const ReportQuery(this.kind, this.account);
  final ReportKind kind;
  final int account;
}

class ReportRow {
  ReportRow.fromJson(Json json)
    : title = json['title']! as String,
      ending = json['ending'] as String?,
      purchases = json['purchases'] as int?,
      fields = [
        for (final row in json['fields']! as List)
          ((row as List)[0] as String, row[1] as String),
      ],
      amounts = [
        for (final row in json['amounts']! as List)
          ((row as List)[0] as String, row[1] as int),
      ];
  final String title;
  final String? ending;
  final int? purchases;
  final List<(String, String)> fields;
  final List<(String, int)> amounts;
}

typedef Json = Map<String, Object?>;

class Directory {
  Directory.fromJson(Json json)
    : version = json['version']! as int,
      partial = json['partial'] == true,
      sources = (json['sources']! as List)
          .cast<Json>()
          .map(Source.fromJson)
          .toList();
  final int version;
  final bool partial;
  final List<Source> sources;
}

class Source {
  Source.fromJson(Json json)
    : label = json['label']! as String,
      balance = json['balance'] as int?,
      recipients = (json['recipients']! as List)
          .cast<Json>()
          .map(Recipient.fromJson)
          .toList();
  final String label;
  final int? balance;
  final List<Recipient> recipients;
}

class Recipient {
  Recipient.fromJson(Json item)
    : ownAccount = item['own_account'] == true,
      canCheckLimits = item['can_check_limits'] == true,
      active = item['active'] as bool?,
      owner = item['owner'] as String?,
      nickname = item['nickname'] as String?,
      bic = item['bic'] as String?,
      activation = DateTime.tryParse(
        item['activation'] as String? ?? '',
      )?.toUtc(),
      label = [
        item['label']! as String,
        if (item['bank'] case final String bank) bank,
        if (item['ending'] case final String last) '•••• $last',
      ].join(' · ');
  final String? owner;
  final String? nickname;
  final String? bic;
  final DateTime? activation;
  String? get activationLabel => activation == null
      ? null
      : 'Activation · ${DateFormat('d MMM y, HH:mm').format(activation!)} UTC';
  bool matches(String filter) => [label, owner, nickname, bic]
      .whereType<String>()
      .any((v) => v.toLowerCase().contains(filter.toLowerCase()));
  final bool ownAccount;
  bool get canTransfer =>
      ownAccount ? canCheckLimits && active != false : active == true;
  final bool canCheckLimits;
  final bool? active;
  final String label;
}

class TransferLimit {
  TransferLimit.fromJson(Json json)
    : label = switch (json['kind']) {
        'standard' => 'Standard',
        'instant' => 'Instant',
        'scheduled' => 'Scheduled',
        _ => throw const FormatException(),
      },
      message = json['message'] as String?,
      minimum = json['minimum'] as int?,
      maximum = json['maximum'] as int?,
      inactive = json['inactive']! as bool;

  final String label;
  final String? message;
  final int? minimum;
  final int? maximum;
  final bool inactive;

  String? check(int? cents) {
    if (inactive) return 'Beneficiary not active';
    if (maximum == 0) return 'Unavailable';
    if (cents == null) return null;
    if (minimum != null && cents < minimum!) return 'Below minimum';
    if (maximum != null && cents > maximum!) return 'Above maximum';
    return 'Within reported limits';
  }
}

int? euroCents(String input) {
  final text = input.trim().replaceAll(',', '.');
  if (!RegExp(r'^\d{1,10}(\.\d{1,2})?$').hasMatch(text)) return null;
  final parts = text.split('.');
  final value =
      int.parse(parts.first) * 100 +
      (parts.length == 1 ? 0 : int.parse(parts.last.padRight(2, '0')));
  return value == 0 ? null : value;
}
