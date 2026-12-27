import 'package:flutter/services.dart';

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

  static Future<void> start() =>
      _call('start').timeout(const Duration(seconds: 2), onTimeout: () => null);
  static Future<String?> read() => _call('read');
  static void stop() => _call('stop').ignore();
}
