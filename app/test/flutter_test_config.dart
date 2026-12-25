import 'dart:async';

import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

Future<void> testExecutable(FutureOr<void> Function() run) async {
  TestWidgetsFlutterBinding.ensureInitialized();
  await (FontLoader(
    'Bricolage Grotesque',
  )..addFont(rootBundle.load('assets/fonts/BricolageGrotesque.ttf'))).load();
  await run();
}
