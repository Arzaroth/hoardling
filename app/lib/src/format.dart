import 'package:intl/intl.dart';

String money(int minor, String currency, int minorDigits, {bool sign = false}) {
  final digits = minor
      .toString()
      .replaceFirst('-', '')
      .padLeft(minorDigits + 1, '0');
  final split = digits.length - minorDigits;
  final whole = digits
      .substring(0, split)
      .replaceAllMapped(_group, (match) => '\u202f${match[0]}');
  final cents = minorDigits == 0 ? '' : ',${digits.substring(split)}';
  final symbol = currency == 'EUR'
      ? '€'
      : NumberFormat.simpleCurrency(
          name: currency,
          locale: 'en',
        ).currencySymbol;
  final text = '$whole$cents\u00a0$symbol';
  if (minor < 0) return '\u2212$text';
  return sign && minor > 0 ? '+$text' : text;
}

final _group = RegExp(r'(?<=\d)\d{3}(?=(?:\d{3})*$)');
final _date = RegExp(
  r'^(\d{4})-(\d{2})-(\d{2})(?:T(\d{2}:\d{2}(?::\d{2}(?:\.\d+)?)?(?:Z|[+-]\d{2}:?\d{2})?))?$',
);

String displayDate(DateTime date) => DateFormat('dd/MM/yyyy').format(date);

String bankDate(String value) {
  final match = _date.firstMatch(value);
  if (match == null) return value;
  final day = DateTime.tryParse(value.substring(0, 10));
  if (day == null ||
      day.day != int.parse(match[3]!) ||
      day.month != int.parse(match[2]!)) {
    return value;
  }
  final time = match[4];
  return time == null ? displayDate(day) : '${displayDate(day)} $time';
}

String bankDetail(String detail) =>
    detail.split(' · ').map(bankDate).join(' · ');

bool matchesAmount(String amount, String query) {
  String normalized(String text) => text
      .replaceAll(RegExp(r'[\s\u202f\u00a0]'), '')
      .replaceAll('.', ',')
      .replaceAll('-', '−');
  final search = normalized(query);
  final term = search.startsWith('€') ? search.substring(1) : search;
  return normalized(amount).contains(term);
}

String dayName(DateTime? day, DateTime now) {
  if (day == null) return 'No date given';
  final age = DateTime.utc(
    now.year,
    now.month,
    now.day,
  ).difference(DateTime.utc(day.year, day.month, day.day)).inDays;
  return switch (age) {
    0 => 'Today',
    1 => 'Yesterday',
    _ => DateFormat(
      day.year == now.year ? 'EEEE d MMMM' : 'd MMMM y',
    ).format(day),
  };
}

String readAt(DateTime time, DateTime now) {
  final clock = DateFormat('HH:mm').format(time);
  final day = dayName(time, now);
  return switch (day) {
    'Today' => 'today at $clock',
    'Yesterday' => 'yesterday at $clock',
    _ => '$day at $clock',
  };
}
