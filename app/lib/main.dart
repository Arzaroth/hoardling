import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_localizations/flutter_localizations.dart';

import 'src/banks.dart';
import 'src/engine.dart';
import 'src/protection.dart';
import 'src/theme.dart';

void main() => runApp(
  HoardlingApp(
    banks: [FortuneoReader(const LiveClient())],
    storage: const MethodChannel('hoardling/snapshots'),
  ),
);

class HoardlingApp extends StatelessWidget {
  const HoardlingApp({required this.storage, required this.banks, super.key});

  final List<BankReader> banks;
  final MethodChannel storage;

  @override
  Widget build(BuildContext context) => Protection(
    storage: storage,
    bankIds: {for (final bank in banks) bank.choice.id},
    onLock: () {
      for (final bank in banks) {
        bank.pause();
      }
    },
    onClose: () {
      for (final bank in banks) {
        bank.close();
      }
    },
    builder: (context, access) => MaterialApp(
      key: ValueKey(access.showLockScreen),
      title: 'Hoardling',
      supportedLocales: const [Locale('en', 'GB')],
      localizationsDelegates: GlobalMaterialLocalizations.delegates,
      debugShowCheckedModeBanner: false,
      theme: light,
      darkTheme: dark,
      builder: (context, navigator) => Stack(
        fit: StackFit.expand,
        children: [
          Offstage(
            offstage: access.pausedSignIn,
            child: TickerMode(enabled: !access.pausedSignIn, child: navigator!),
          ),
          if (access.checkingReturn)
            ColoredBox(color: Theme.of(context).scaffoldBackgroundColor)
          else if (access.pausedSignIn)
            Locked(access: access),
        ],
      ),
      home: access.showLockScreen || !access.enabled
          ? Locked(access: access)
          : BankPicker(access: access, banks: banks),
    ),
  );
}
