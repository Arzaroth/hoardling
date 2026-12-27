import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'src/banks.dart';
import 'src/engine.dart';
import 'src/home.dart';
import 'src/protection.dart';
import 'src/theme.dart';

void main() => runApp(
  HoardlingApp(
    engine: const NativeEngine(),
    banks: [if (appFlavor == 'personal') FortuneoReader(const LiveClient())],
    storage: const MethodChannel('hoardling/snapshots'),
  ),
);

class HoardlingApp extends StatelessWidget {
  const HoardlingApp({
    required this.engine,
    this.storage,
    this.banks = const [],
    super.key,
  });

  final Engine engine;
  final List<BankReader> banks;
  final MethodChannel? storage;

  @override
  Widget build(BuildContext context) => Protection(
    storage: storage,
    onLock: banks.isEmpty
        ? null
        : () {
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
      home: access.showLockScreen || (banks.isNotEmpty && !access.enabled)
          ? Locked(access: access)
          : banks.isEmpty
          ? Home(engine: engine, access: access)
          : BankPicker(engine: engine, access: access, banks: banks),
    ),
  );
}
