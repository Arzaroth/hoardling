import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'account.dart';
import 'account_page.dart';
import 'engine.dart';
import 'protection.dart';
import 'sign_in.dart';
import 'theme.dart';

class Home extends StatefulWidget {
  const Home({
    required this.access,
    required this.bank,
    required this.onBack,
    super.key,
  });

  final BankReader bank;
  final VoidCallback onBack;
  final Access access;

  @override
  State<Home> createState() => _HomeState();
}

class _HomeState extends State<Home> {
  late final Account account;

  @override
  void initState() {
    super.initState();
    final reader = widget.bank;
    reader.ask = (prompt, {required useSmsConsent}) =>
        widget.access.duringInput(
          () => askSignIn(
            context,
            reader.choice.name,
            prompt,
            widget.access,
            useSmsConsent: useSmsConsent,
          ),
        );
    final choice = reader.choice;
    account = Account(
      reader,
      choice,
      reading: widget.access.saved(choice.id),
      onRead: widget.access.record,
    );
  }

  @override
  void dispose() {
    widget.bank.ask = null;
    account.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => AnnotatedRegion(
    value: SystemUiOverlayStyle.light.copyWith(
      statusBarColor: Colors.transparent,
      systemNavigationBarColor: Colors.transparent,
    ),
    child: Scaffold(
      body: SafeArea(
        bottom: false,
        child: Column(
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(6, 4, 10, 2),
              child: Row(
                children: [
                  IconButton(
                    onPressed: widget.onBack,
                    tooltip: 'Choose your bank',
                    icon: const Icon(Icons.arrow_back, color: Hoard.butter),
                  ),
                  Expanded(
                    child: Text(
                      widget.bank.choice.name,
                      style: Theme.of(
                        context,
                      ).textTheme.titleLarge?.copyWith(color: Hoard.butter),
                    ),
                  ),
                  TextButton.icon(
                    icon: const Icon(Icons.lock_outline_rounded, size: 18),
                    onPressed: widget.access.lock,
                    style: TextButton.styleFrom(foregroundColor: Hoard.butter),
                    label: const Text('Lock'),
                  ),
                ],
              ),
            ),
            if (widget.access.error case final message?)
              Padding(
                padding: const EdgeInsets.symmetric(horizontal: 24),
                child: Text(message, style: const TextStyle(color: Hoard.gold)),
              ),
            Expanded(child: AccountPage(account: account)),
          ],
        ),
      ),
    ),
  );
}
