import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'engine.dart';

Future<String?> askFortuneo(BuildContext context, Prompt prompt) =>
    showModalBottomSheet<String>(
      context: context,
      isScrollControlled: true,
      useSafeArea: true,
      builder: (_) => AutofillGroup(
        onDisposeAction: AutofillContextAction.cancel,
        child: _SignIn(prompt),
      ),
    );

class _SignIn extends StatefulWidget {
  const _SignIn(this.prompt);
  final Prompt prompt;

  @override
  State<_SignIn> createState() => _SignInState();
}

class _SignInState extends State<_SignIn> {
  final input = TextEditingController();
  bool submitted = false;

  @override
  void dispose() {
    input.dispose();
    super.dispose();
  }

  void submit() {
    final answer = widget.prompt == Prompt.confirm ? 'yes' : input.text;
    if (submitted || answer.isEmpty) return;
    submitted = true;
    input.clear();
    Navigator.pop(context, answer);
  }

  @override
  Widget build(BuildContext context) {
    final prompt = widget.prompt;
    final (label, action, help) = switch (prompt) {
      Prompt.customer => (
        'Customer ID',
        'Continue',
        'Use your Fortuneo website login. This private prototype contacts Fortuneo directly.',
      ),
      Prompt.password => (
        'Password',
        'Sign in',
        'Hoardling sends your login once and does not save it. Stop if you did not start this sign-in.',
      ),
      Prompt.confirm => (
        'Sign-in SMS',
        'Request one SMS',
        'Fortuneo requires verification. Request a code only for this sign-in. Read it from the notification. Switching apps cancels sign-in.',
      ),
      Prompt.code => (
        'SMS code',
        'Verify sign-in',
        'Check the SMS is for this sign-in. Cancel if it mentions a payment, a recipient or any other action.',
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
            Text('Fortuneo · $label', style: text.headlineSmall),
            const SizedBox(height: 8),
            Text(help, style: text.bodyLarge),
            const SizedBox(height: 20),
            if (prompt != Prompt.confirm) ...[
              TextField(
                controller: input,
                autofocus: true,
                obscureText: true,
                autocorrect: false,
                enableSuggestions: false,
                enableIMEPersonalizedLearning: false,
                autofillHints: switch (prompt) {
                  Prompt.customer => const [AutofillHints.username],
                  Prompt.password => const [AutofillHints.password],
                  _ => null,
                },
                keyboardType: prompt == Prompt.code
                    ? TextInputType.number
                    : TextInputType.visiblePassword,
                inputFormatters: prompt == Prompt.code
                    ? [FilteringTextInputFormatter.digitsOnly]
                    : null,
                decoration: InputDecoration(
                  labelText: label,
                  border: const OutlineInputBorder(),
                ),
                onSubmitted: (_) => submit(),
              ),
              const SizedBox(height: 16),
            ],
            FilledButton(onPressed: submit, child: Text(action)),
            TextButton(
              onPressed: () => Navigator.pop(context),
              child: const Text('Cancel'),
            ),
          ],
        ),
      ),
    );
  }
}
