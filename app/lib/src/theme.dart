import 'package:flutter/material.dart';

class Hoard extends ThemeExtension<Hoard> {
  const Hoard({
    required this.lagoon,
    required this.mist,
    required this.quiet,
    required this.credit,
  });

  static const ink = Color(0xff141844);
  static const iris = Color(0xff394CD5);
  static const thread = Color(0xff91ABFF);
  static const butter = Color(0xFFF8F9FF);
  static const gold = Color(0xFFFFBE89);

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
  sheet: const Color(0xFFF6F7FF),
  ink: const Color(0xFF14183E),
  action: const Color(0xFF293AC5),
  onAction: Colors.white,
  hoard: const Hoard(
    lagoon: Color(0xFF202D97),
    mist: Color(0xFFD0D9FF),
    quiet: Color(0xFF51597B),
    credit: Color(0xFF006B54),
  ),
);

final dark = _theme(
  brightness: Brightness.dark,
  sheet: const Color(0xFF11142D),
  ink: const Color(0xFFF0F2FF),
  action: const Color(0xFFB7C3FF),
  onAction: const Color(0xFF13206D),
  hoard: const Hoard(
    lagoon: Color(0xFF151E6C),
    mist: Color(0xFFC3CDFF),
    quiet: Color(0xFFAEB7DF),
    credit: Color(0xFF79E6C1),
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
        secondary: action,
        onSurfaceVariant: hoard.quiet,
        surfaceContainer: Color.alphaBlend(
          action.withValues(alpha: .065),
          sheet,
        ),
        surfaceContainerHighest: Color.alphaBlend(
          action.withValues(alpha: .11),
          sheet,
        ),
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
        56,
        680,
        1,
      ).copyWith(color: Hoard.butter, letterSpacing: -1.5),
      headlineSmall: style(30, 690, 1.15).copyWith(letterSpacing: -0.8),
      titleLarge: style(20, 650, 1.25),
      titleMedium: style(
        16,
        625,
        1.3,
      ).copyWith(fontFeatures: const [FontFeature.tabularFigures()]),
      bodyLarge: style(16, 475, 1.35),
      bodyMedium: style(14, 460, 1.4),
      labelLarge: style(16, 600, 1.2),
    ),
    appBarTheme: AppBarTheme(
      backgroundColor: sheet,
      foregroundColor: ink,
      elevation: 0,
      scrolledUnderElevation: 0,
      centerTitle: false,
      titleTextStyle: style(24, 710, 1.15),
    ),
    filledButtonTheme: FilledButtonThemeData(
      style: FilledButton.styleFrom(
        minimumSize: const Size(56, 54),
        textStyle: style(17, 660, 1.2),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16)),
      ),
    ),
    outlinedButtonTheme: OutlinedButtonThemeData(
      style: OutlinedButton.styleFrom(
        minimumSize: const Size(48, 48),
        side: BorderSide(color: scheme.outlineVariant),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
      ),
    ),
    textButtonTheme: TextButtonThemeData(
      style: TextButton.styleFrom(minimumSize: const Size(48, 48)),
    ),
    inputDecorationTheme: InputDecorationTheme(
      filled: true,
      fillColor: scheme.surfaceContainer,
      contentPadding: const EdgeInsets.symmetric(horizontal: 18, vertical: 18),
      border: OutlineInputBorder(
        borderRadius: BorderRadius.circular(16),
        borderSide: BorderSide.none,
      ),
      enabledBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(16),
        borderSide: BorderSide.none,
      ),
      focusedBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(16),
        borderSide: BorderSide(width: 2, color: action),
      ),
    ),
    dividerTheme: DividerThemeData(
      color: scheme.outlineVariant.withValues(alpha: .6),
      thickness: 1,
    ),
    bottomSheetTheme: BottomSheetThemeData(
      backgroundColor: sheet,
      showDragHandle: true,
    ),
  );
}
