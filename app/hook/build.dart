import 'dart:io';

import 'package:code_assets/code_assets.dart';
import 'package:hooks/hooks.dart';

Future<void> main(List<String> args) => build(args, (input, output) async {
  if (!input.config.buildCodeAssets) return;
  final code = input.config.code;
  final triple = switch ((code.targetOS, code.targetArchitecture)) {
    (OS.android, Architecture.arm64) => 'aarch64-linux-android',
    (OS.android, Architecture.x64) => 'x86_64-linux-android',
    (OS.linux, Architecture.x64) => 'x86_64-unknown-linux-gnu',
    (final os, final architecture) => throw BuildError(
      message: 'Hoardling has no Rust target for $os on $architecture.',
    ),
  };
  final release = code.targetOS != OS.current;
  final root = input.packageRoot.resolve('../');
  final target = root.resolve('target/app/');

  final environment = <String, String>{};
  if (code.targetOS == OS.android) {
    final api = code.android.targetNdkApi;
    final compiler = code.cCompiler!.compiler.resolve('$triple$api-clang');
    final key = triple.replaceAll('-', '_');
    environment.addAll({
      'CC_$key': compiler.toFilePath(),
      'AR_$key': code.cCompiler!.archiver.toFilePath(),
      'CARGO_TARGET_${key.toUpperCase()}_LINKER': compiler.toFilePath(),
    });
  }

  final cargo = await Process.start(
    'cargo',
    [
      'build',
      '--locked',
      '--package=hoardling-bridge',
      '--lib',
      '--target=$triple',
      '--target-dir=${target.toFilePath()}',
      if (release) '--release',
    ],
    workingDirectory: root.toFilePath(),
    environment: environment,
    mode: ProcessStartMode.inheritStdio,
  );
  if (await cargo.exitCode != 0) {
    throw BuildError(message: 'The Rust bridge did not build for $triple.');
  }

  const name = 'libhoardling_bridge.so';
  final library = target.resolve(
    "$triple/${release ? 'release' : 'debug'}/$name",
  );
  final bundled = input.outputDirectory.resolve(name);
  await File.fromUri(library).copy(bundled.toFilePath());
  output.assets.code.add(
    CodeAsset(
      package: input.packageName,
      name: 'src/engine.dart',
      linkMode: DynamicLoadingBundled(),
      file: bundled,
    ),
  );
  for (final folder in ['src/', 'bridge/src/']) {
    final files = Directory.fromUri(root.resolve(folder));
    output.dependencies.addAll([
      await for (final file in files.list(recursive: true))
        if (file is File) file.uri,
    ]);
  }
  output.dependencies.addAll([
    for (final file in [
      'Cargo.toml',
      'Cargo.lock',
      'bridge/Cargo.toml',
      'rust-toolchain.toml',
    ])
      root.resolve(file),
  ]);
});
