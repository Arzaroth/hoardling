import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:hoardling/src/engine.dart';
import 'package:hoardling/src/model.dart';

void main() {
  const engine = NativeEngine();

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

  test('reads the Rust demo and reports its failures', () async {
    final accounts = await engine.accounts();
    expect(accounts.map((account) => account.name), ['Everyday', 'Savings']);
    final id = accounts.first.id;

    await expectLater(
      engine.refresh(id),
      throwsA(
        isA<Problem>().having(
          (problem) => problem.kind,
          'kind',
          ProblemKind.signInRequired,
        ),
      ),
    );

    await engine.connect(id);
    final first = await engine.refresh(id);
    expect(first.currency, 'EUR');
    expect(first.transactions.first.label, 'Boulangerie des Halles');
    expect(first.transactions.map((row) => row.day), everyElement(isNotNull));

    await engine.setNextDemoRefresh(DemoOutcome.unavailable);
    await expectLater(engine.refresh(id), throwsA(isA<Problem>()));
    final second = await engine.refresh(id);
    expect(second.balanceMinor, first.balanceMinor - 280);
    await engine.disconnect(id);
  });
}
