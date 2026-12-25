import 'package:flutter/material.dart';

import 'src/engine.dart';
import 'src/home.dart';
import 'src/theme.dart';

void main() => runApp(const HoardlingApp(engine: NativeEngine()));

class HoardlingApp extends StatelessWidget {
  const HoardlingApp({required this.engine, super.key});

  final Engine engine;

  @override
  Widget build(BuildContext context) => MaterialApp(
    title: 'Hoardling',
    debugShowCheckedModeBanner: false,
    theme: light,
    darkTheme: dark,
    home: Home(engine: engine),
  );
}
