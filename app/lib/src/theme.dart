import 'package:flutter/material.dart';

class Hoard extends ThemeExtension<Hoard> {
  const Hoard({
    required this.lagoon,
    required this.mist,
    required this.quiet,
    required this.credit,
  });

  static const butter = Color(0xFFFFF1C1);
  static const gold = Color(0xFFFFCC5E);

  final Color lagoon;
  final Color mist;
  final Color quiet;
  final Color credit;

  static Hoard of(BuildContext context) => Theme.of(context).extension()!;

  @override
  Hoard copyWith() => this;

  @override
  Hoard lerp(Hoard? other, double t) => t < 0.5 ? this : other ?? this;
}

final light = _theme(
  brightness: Brightness.light,
  sheet: const Color(0xFFF2FAF8),
  ink: const Color(0xFF0E3336),
  action: const Color(0xFF5A45B0),
  onAction: Colors.white,
  hoard: const Hoard(
    lagoon: Color(0xFF0B4F55),
    mist: Color(0xFFB4DAD3),
    quiet: Color(0xFF4B6B6E),
    credit: Color(0xFF08735A),
  ),
);

final dark = _theme(
  brightness: Brightness.dark,
  sheet: const Color(0xFF0A1E23),
  ink: const Color(0xFFE3F2EF),
  action: const Color(0xFFB9ABFF),
  onAction: const Color(0xFF241A52),
  hoard: const Hoard(
    lagoon: Color(0xFF07343A),
    mist: Color(0xFFA3CCC5),
    quiet: Color(0xFF8FB0AE),
    credit: Color(0xFF6FDCB4),
  ),
);

ThemeData _theme({
  required Brightness brightness,
  required Color sheet,
  required Color ink,
  required Color action,
  required Color onAction,
  required Hoard hoard,
}) {
  final scheme =
      ColorScheme.fromSeed(
        seedColor: hoard.lagoon,
        brightness: brightness,
      ).copyWith(
        primary: action,
        onPrimary: onAction,
        surface: sheet,
        onSurface: ink,
      );
  final base = ThemeData(
    colorScheme: scheme,
    fontFamily: 'Bricolage Grotesque',
    scaffoldBackgroundColor: hoard.lagoon,
    extensions: [hoard],
  );
  TextStyle style(double size, double weight, double height) => TextStyle(
    fontFamily: 'Bricolage Grotesque',
    fontSize: size,
    height: height,
    letterSpacing: 0,
    color: ink,
    fontVariations: [
      FontVariation.weight(weight),
      FontVariation.opticalSize(size.clamp(12, 96)),
    ],
  );
  return base.copyWith(
    textTheme: base.textTheme.copyWith(
      displayLarge: style(
        60,
        700,
        1,
      ).copyWith(color: Hoard.butter, letterSpacing: -1.5),
      headlineSmall: style(26, 650, 1.2),
      titleLarge: style(20, 650, 1.25),
      titleMedium: style(17, 600, 1.3),
      bodyLarge: style(17, 450, 1.35),
      bodyMedium: style(15, 420, 1.4),
      labelLarge: style(16, 600, 1.2),
    ),
    bottomSheetTheme: BottomSheetThemeData(
      backgroundColor: sheet,
      showDragHandle: true,
    ),
  );
}
