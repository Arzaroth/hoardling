import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'sms.dart';

class OtpFields extends StatefulWidget {
  const OtpFields({
    this.smsFill = SmsFill.off,
    this.allowAutofill = true,
    required this.onChanged,
    super.key,
  });
  final SmsFill smsFill;
  final bool allowAutofill;
  final ValueChanged<String> onChanged;

  @override
  State<OtpFields> createState() => _OtpFieldsState();
}

class _OtpFieldsState extends State<OtpFields> {
  // Android keyboards only report backspace when there is text to delete.
  static const _empty = '\u200b';
  final fields = List.generate(
    6,
    (i) => TextEditingController(text: i == 0 ? '' : _empty),
  );
  final focus = List.generate(6, (_) => FocusNode());
  bool edited = false;
  String? feedback;

  @override
  void initState() {
    super.initState();
    if (widget.smsFill != SmsFill.off) _read();
  }

  Future<void> _read() async {
    final automatic = widget.smsFill == SmsFill.automatic;
    if (automatic) feedback = 'Waiting for a Fortuneo sign-in SMS…';
    var code = await SmsConsent.read(widget.smsFill);
    if (!mounted || edited) return;
    if (automatic && code == 'unmatched') {
      setState(
        () => feedback =
            'SMS received, but it didn’t match a Fortuneo sign-in. Still listening.',
      );
      code = await SmsConsent.read(widget.smsFill);
      if (!mounted || edited) return;
    }
    if (code == null) {
      if (widget.smsFill == SmsFill.automatic) {
        setState(
          () => feedback = 'Autofill stopped. Paste or type the sign-in code.',
        );
      }
      return;
    }
    if (RegExp(r'^[0-9]{6}$').hasMatch(code)) {
      setState(
        () => feedback =
            'Code filled. Verify only if the SMS is for this sign-in.',
      );
      _fill(code);
    } else {
      setState(
        () => feedback =
            'Couldn’t identify a single sign-in code. Only enter a code for this sign-in.',
      );
    }
  }

  @override
  void dispose() {
    for (final node in focus) {
      node.dispose();
    }
    for (final field in fields) {
      field.dispose();
    }
    super.dispose();
  }

  void _fill(String code) {
    for (var i = 0; i < fields.length; i++) {
      fields[i].text = code[i];
    }
    widget.onChanged(code);
    FocusScope.of(context).unfocus();
  }

  void _select(int i) {
    focus[i].requestFocus();
    final length = fields[i].text.length;
    fields[i].selection = TextSelection(
      baseOffset: fields[i].text == _empty ? length : 0,
      extentOffset: length,
    );
  }

  TextEditingValue _format(TextEditingValue old, TextEditingValue update) {
    final digits = update.text.replaceAll(_empty, '');
    if (RegExp(r'^(?:[0-9]?|[0-9]{6})$').hasMatch(digits)) {
      return update;
    }
    if (RegExp(r'^[0-9]$').hasMatch(old.text) &&
        RegExp(r'^[0-9]{2}$').hasMatch(digits)) {
      return TextEditingValue(
        text: digits[update.selection.extentOffset == 1 ? 0 : 1],
      );
    }
    return old;
  }

  void _change(int index, String value) {
    if (!edited && widget.smsFill != SmsFill.off) SmsConsent.stop();
    edited = true;
    final digits = value.replaceAll(_empty, '');
    if (digits.length == 6) {
      _fill(digits);
      return;
    }
    if (digits.isEmpty) {
      fields[index].text = index == 0 ? '' : _empty;
      if (index > 0) _select(index - 1);
    } else {
      fields[index].text = digits[digits.length - 1];
      if (index < 5) _select(index + 1);
    }
    widget.onChanged(fields.map((f) => f.text).join().replaceAll(_empty, ''));
  }

  @override
  Widget build(BuildContext context) => Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    children: [
      if (!edited && feedback != null)
        Padding(
          padding: const EdgeInsets.only(bottom: 12),
          child: Semantics(liveRegion: true, child: Text(feedback!)),
        ),
      _digits(),
    ],
  );

  Widget _digits() => Row(
    textDirection: TextDirection.ltr,
    children: [
      for (var i = 0; i < fields.length; i++)
        Expanded(
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 3),
            child: Semantics(
              label: 'Digit ${i + 1} of 6',
              child: TextField(
                controller: fields[i],
                focusNode: focus[i],
                autofocus: i == 0,
                autocorrect: false,
                enableSuggestions: false,
                enableIMEPersonalizedLearning: false,
                obscureText: true,
                obscuringCharacter: fields[i].text == _empty ? _empty : '•',
                textAlign: TextAlign.center,
                keyboardType: TextInputType.number,
                autofillHints: !widget.allowAutofill
                    ? null
                    : [
                        if (i == 0) AutofillHints.oneTimeCode,
                        'smsOTPCode${i + 1}',
                      ],
                style: Theme.of(context).textTheme.titleLarge,
                decoration: const InputDecoration(
                  border: OutlineInputBorder(),
                  contentPadding: EdgeInsets.symmetric(vertical: 14),
                ),
                inputFormatters: [TextInputFormatter.withFunction(_format)],
                onTap: () => _select(i),
                onChanged: (value) => _change(i, value),
              ),
            ),
          ),
        ),
    ],
  );
}
