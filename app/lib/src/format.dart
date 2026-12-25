import 'dart:math';

import 'package:intl/intl.dart';

String money(int minor, String currency, int minorDigits, {bool sign = false}) {
  final text = NumberFormat.simpleCurrency(
    name: currency,
    decimalDigits: minorDigits,
  ).format(minor.abs() / pow(10, minorDigits));
  if (minor < 0) return '\u2212$text';
  return sign && minor > 0 ? '+$text' : text;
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
