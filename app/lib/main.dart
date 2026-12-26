import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'src/engine.dart';
import 'src/home.dart';
import 'src/protection.dart';
import 'src/theme.dart';

void main() => runApp(
  const HoardlingApp(
    engine: NativeEngine(),
    storage: MethodChannel('hoardling/snapshots'),
  ),
);

class HoardlingApp extends StatelessWidget {
  const HoardlingApp({required this.engine, this.storage, super.key});

  final Engine engine;
  final MethodChannel? storage;

  @override
  Widget build(BuildContext context) => Protection(
    storage: storage,
    builder: (context, access) => MaterialApp(
      key: ValueKey(access.locked),
      title: 'Hoardling',
      debugShowCheckedModeBanner: false,
      theme: light,
      darkTheme: dark,
      home: access.locked
          ? Locked(access: access)
          : Home(engine: engine, access: access),
    ),
  );
}
