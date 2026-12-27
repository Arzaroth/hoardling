import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:hoardling/src/engine.dart';
import 'package:hoardling/src/model.dart';

void main() {
  test(
    'Linux opens the native reader with live transport blocked',
    () async {
      final reader = FortuneoReader(const LiveClient());
      await expectLater(
        reader.connect('fortuneo'),
        throwsA(
          isA<Problem>().having(
            (problem) => problem.message,
            'message',
            'Sign-in or refresh cancelled.',
          ),
        ),
      );
      reader.close();
    },
    skip: !Platform.isLinux,
  );
}
