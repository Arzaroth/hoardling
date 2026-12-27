import 'package:flutter/material.dart';

import 'engine.dart';
import 'otp.dart';
import 'protection.dart';

Future<SignInAnswer?> askSignIn(
  BuildContext context,
  String bank,
  Prompt prompt,
  Access access, {
  required bool useSmsConsent,
}) => showModalBottomSheet<SignInAnswer>(
  context: context,
  isScrollControlled: true,
  useSafeArea: true,
  builder: (_) => AutofillGroup(
    onDisposeAction: AutofillContextAction.cancel,
    child: _SignIn(bank, prompt, access, useSmsConsent),
  ),
);

class _SignIn extends StatefulWidget {
  const _SignIn(this.bank, this.prompt, this.access, this.useSmsConsent);
  final bool useSmsConsent;
  final String bank;
  final Prompt prompt;
  final Access access;

  @override
  State<_SignIn> createState() => _SignInState();
}

class _SignInState extends State<_SignIn> {
  final input = TextEditingController();
  final password = TextEditingController();
  bool submitted = false;
  bool shareSms = false;

  @override
  void dispose() {
    input.dispose();
    password.dispose();
    super.dispose();
  }

  void submit() {
    if (submitted || widget.access.locked) return;
    final value = widget.prompt == Prompt.confirm ? 'yes' : input.text;
    final secret = widget.prompt == Prompt.customer ? password.text : null;
    if (widget.prompt == Prompt.code && value.length != 6) return;
    if (value.isEmpty || secret == '') return;
    submitted = true;
    input.clear();
    password.clear();
    Navigator.pop(context, (
      value: value,
      password: secret,
      useSmsConsent: shareSms,
    ));
  }

  @override
  Widget build(BuildContext context) {
    final prompt = widget.prompt;
    final (label, action, help) = switch (prompt) {
      Prompt.customer => (
        'Sign in',
        'Sign in',
        'Use your ${widget.bank} website login. You can switch to your password manager for up to 30 seconds without unlocking again.',
      ),
      Prompt.confirm => (
        'Sign-in SMS',
        'Request one SMS',
        '${widget.bank} requires verification. Request a code only for this sign-in.',
      ),
      Prompt.code => (
        'SMS code',
        'Verify sign-in',
        'Use a suggested code or enter six digits. Check that the SMS is for this sign-in. Cancel if it mentions a payment, a recipient or any other action.',
      ),
    };
    final text = Theme.of(context).textTheme;
    return SafeArea(
      child: SingleChildScrollView(
        padding: EdgeInsets.fromLTRB(
          24,
          0,
          24,
          20 + MediaQuery.viewInsetsOf(context).bottom,
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Row(
              children: [
                Icon(
                  prompt == Prompt.customer
                      ? Icons.lock_outline_rounded
                      : Icons.sms_outlined,
                  color: Theme.of(context).colorScheme.primary,
                  size: 28,
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: Text(
                    '${widget.bank} · $label',
                    style: text.headlineSmall,
                  ),
                ),
              ],
            ),
            const SizedBox(height: 8),
            Text(
              help,
              style: text.bodyLarge?.copyWith(
                color: Theme.of(context).colorScheme.onSurfaceVariant,
              ),
            ),
            const SizedBox(height: 20),
            if (prompt == Prompt.customer) ...[
              _field('Customer ID', input, AutofillHints.username),
              _field('Password', password, AutofillHints.password),
            ],
            if (prompt == Prompt.confirm)
              SwitchListTile(
                contentPadding: EdgeInsets.zero,
                title: const Text('Fill from SMS'),
                subtitle: const Text(
                  'Ask Google to share this message with Hoardling. Leave off to use keyboard autofill or paste.',
                ),
                value: shareSms,
                onChanged: (value) => setState(() => shareSms = value),
              ),
            if (prompt == Prompt.code)
              Padding(
                padding: const EdgeInsets.only(bottom: 16),
                child: OtpFields(
                  useSmsConsent: widget.useSmsConsent,
                  onChanged: (code) => setState(() => input.text = code),
                ),
              ),
            FilledButton(
              onPressed: prompt == Prompt.code && input.text.length != 6
                  ? null
                  : submit,
              child: Text(action),
            ),
            TextButton(
              onPressed: () => Navigator.pop(context),
              child: const Text('Cancel'),
            ),
          ],
        ),
      ),
    );
  }

  Widget _field(String label, TextEditingController controller, String hint) {
    final username = hint == AutofillHints.username;
    return Padding(
      padding: const EdgeInsets.only(bottom: 16),
      child: TextField(
        controller: controller,
        autofocus: username,
        obscureText: true,
        autocorrect: false,
        enableSuggestions: false,
        enableIMEPersonalizedLearning: false,
        autofillHints: [hint],
        keyboardType: TextInputType.visiblePassword,
        textInputAction: username ? TextInputAction.next : TextInputAction.done,
        decoration: InputDecoration(
          labelText: label,
          prefixIcon: Icon(username ? Icons.person_outline : Icons.key_rounded),
        ),
      ),
    );
  }
}
