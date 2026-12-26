import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'src/engine.dart';
import 'src/home.dart';
import 'src/protection.dart';
import 'src/theme.dart';

void main() => runApp(
  HoardlingApp(
    engine: const NativeEngine(),
    personal: appFlavor == 'personal'
        ? FortuneoReader(const LiveClient())
        : null,
    storage: const MethodChannel('hoardling/snapshots'),
  ),
);

class HoardlingApp extends StatelessWidget {
  const HoardlingApp({
    required this.engine,
    this.storage,
    this.personal,
    super.key,
  });

  final Engine engine;
  final FortuneoReader? personal;
  final MethodChannel? storage;

  @override
  Widget build(BuildContext context) => Protection(
    storage: storage,
    onLock: personal?.close,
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
          if (access.pausedSignIn) Locked(access: access),
        ],
      ),
      home: access.showLockScreen || (personal != null && !access.enabled)
          ? Locked(access: access)
          : Home(engine: engine, access: access, personal: personal),
    ),
  );
}
