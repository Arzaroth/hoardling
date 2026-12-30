import 'package:flutter/services.dart';

enum SmsFill { off, once, automatic }

class SmsConsent {
  static const _channel = MethodChannel('hoardling/sms');

  static Future<String?> _call(String method) async {
    try {
      return await _channel.invokeMethod<String>(method);
    } on PlatformException {
      return null;
    } on MissingPluginException {
      return null;
    }
  }

  static Future<bool> automaticEnabled() async =>
      await _call('automaticEnabled') == 'enabled';

  static Future<bool> setAutomatic(bool enable) async =>
      await _call(enable ? 'enableAutomatic' : 'disableAutomatic') ==
      (enable ? 'enabled' : 'disabled');

  static Future<void> start(SmsFill mode) => _call(
    mode == SmsFill.automatic ? 'startAutomatic' : 'start',
  ).timeout(const Duration(seconds: 2), onTimeout: () => null);
  static Future<String?> read(SmsFill mode) =>
      _call(mode == SmsFill.automatic ? 'readAutomatic' : 'read');
  static void stop() => _call('stop').ignore();
}
