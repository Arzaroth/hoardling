sealed class ServiceQuery {
  const ServiceQuery();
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
      recipients = (json['recipients']! as List)
          .cast<Json>()
          .map(
            (item) => (
              canCheckLimits: item['can_check_limits'] == true,
              label: [
                item['label']! as String,
                if (item['bank'] case final String bank) bank,
              ].join(' · '),
            ),
          )
          .toList();
  final String label;
  final List<({String label, bool canCheckLimits})> recipients;
}

class TransferLimit {
  TransferLimit.fromJson(Json json)
    : label = switch (json['kind']) {
        'standard' => 'Standard',
        'instant' => 'Instant',
        'scheduled' => 'Scheduled',
        _ => throw const FormatException(),
      },
      minimum = json['minimum'] as int?,
      maximum = json['maximum'] as int?,
      inactive = json['inactive']! as bool;

  final String label;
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
