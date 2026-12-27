import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'account.dart';
import 'account_page.dart';
import 'actions/workspace.dart';
import 'engine.dart';
import 'model.dart';
import 'protection.dart';
import 'sign_in.dart';
import 'theme.dart';

class Home extends StatefulWidget {
  const Home({
    required this.engine,
    required this.access,
    this.personal,
    this.onBack,
    super.key,
  });

  final Engine engine;
  final BankReader? personal;
  final VoidCallback? onBack;
  final Access access;

  @override
  State<Home> createState() => _HomeState();
}

class _HomeState extends State<Home> {
  final _pages = PageController();
  List<Account> _accounts = const [];
  int _current = 0;
  Problem? _problem;

  @override
  void initState() {
    super.initState();
    final reader = widget.personal;
    if (reader == null) {
      _load();
    } else {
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
      _accounts = [
        Account(
          reader,
          choice,
          reading: widget.access.saved(choice.id),
          onRead: widget.access.record,
        ),
      ];
    }
  }

  Future<void> _load() async {
    try {
      final choices = await widget.engine.accounts();
      if (!mounted) return;
      setState(() {
        _problem = null;
        _accounts = [
          for (final choice in choices)
            Account(
              widget.engine,
              choice,
              reading: widget.access.saved(choice.id),
              onRead: widget.access.record,
            ),
        ];
      });
      if (!widget.access.enabled) {
        for (final account in _accounts) {
          account.connect();
        }
      }
    } on Problem catch (problem) {
      if (mounted) setState(() => _problem = problem);
    }
  }

  @override
  void dispose() {
    widget.personal?.ask = null;
    _pages.dispose();
    for (final account in _accounts) {
      account.dispose();
    }
    super.dispose();
  }

  void _show(int index) {
    if (MediaQuery.disableAnimationsOf(context)) {
      _pages.jumpToPage(index);
    } else {
      _pages.animateToPage(
        index,
        duration: const Duration(milliseconds: 320),
        curve: Curves.easeOutCubic,
      );
    }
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
            Container(
              width: double.infinity,
              padding: const EdgeInsets.fromLTRB(12, 8, 12, 0),
              child: Wrap(
                alignment: WrapAlignment.spaceBetween,
                children: [
                  if (widget.personal case final bank?)
                    Row(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        IconButton(
                          onPressed: widget.onBack,
                          tooltip: 'Choose your bank',
                          icon: const Icon(
                            Icons.arrow_back,
                            color: Hoard.butter,
                          ),
                        ),
                        Padding(
                          padding: const EdgeInsets.all(12),
                          child: Text(
                            '${bank.choice.name} · Read only',
                            style: Theme.of(context).textTheme.titleMedium
                                ?.copyWith(color: Hoard.butter),
                          ),
                        ),
                      ],
                    )
                  else
                    Wrap(
                      children: [
                        for (final (index, account) in _accounts.indexed)
                          _Tab(
                            name: account.choice.name,
                            selected: index == _current,
                            onPressed: () => _show(index),
                          ),
                      ],
                    ),
                  if (widget.access.enabled)
                    TextButton(
                      onPressed: widget.access.lock,
                      style: TextButton.styleFrom(
                        foregroundColor: Hoard.butter,
                      ),
                      child: const Text('Lock'),
                    ),
                  if (widget.personal == null)
                    TextButton(
                      onPressed: widget.access.busy ? null : _openDemo,
                      style: TextButton.styleFrom(foregroundColor: Hoard.gold),
                      child: const Text('Demo data'),
                    ),
                ],
              ),
            ),
            if (widget.access.error case final message?)
              Padding(
                padding: const EdgeInsets.symmetric(horizontal: 24),
                child: Text(message, style: const TextStyle(color: Hoard.gold)),
              ),
            Expanded(
              child: _problem == null
                  ? PageView(
                      controller: _pages,
                      onPageChanged: (index) =>
                          setState(() => _current = index),
                      children: [
                        for (final account in _accounts)
                          AccountPage(account: account),
                      ],
                    )
                  : Center(
                      child: Text(
                        _problem!.message,
                        style: const TextStyle(color: Hoard.butter),
                      ),
                    ),
            ),
          ],
        ),
      ),
    ),
  );

  Future<void> _openDemo() async {
    final outcome = await showModalBottomSheet<DemoOutcome>(
      context: context,
      isScrollControlled: true,
      builder: (context) => _DemoSheet(
        enable:
            !widget.access.available ||
                widget.access.enabled ||
                _accounts.isEmpty ||
                _accounts.any((a) => a.reading == null)
            ? null
            : widget.access.enable,
      ),
    );
    if (outcome == null || !mounted) return;
    await widget.engine.setNextDemoRefresh(outcome);
    if (mounted) await _accounts[_current].refresh();
  }
}

class _Tab extends StatelessWidget {
  const _Tab({
    required this.name,
    required this.selected,
    required this.onPressed,
  });

  final String name;
  final bool selected;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) => Semantics(
    selected: selected,
    child: TextButton(
      onPressed: onPressed,
      style: TextButton.styleFrom(
        foregroundColor: selected ? Hoard.butter : Hoard.of(context).mist,
        textStyle: Theme.of(context).textTheme.titleLarge?.copyWith(
          fontVariations: [FontVariation.weight(selected ? 700 : 400)],
        ),
      ),
      child: Text(name),
    ),
  );
}

class _DemoSheet extends StatelessWidget {
  const _DemoSheet({required this.enable});
  final VoidCallback? enable;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return SafeArea(
      child: SingleChildScrollView(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(24, 0, 24, 12),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text('None of this is real', style: text.headlineSmall),
                  const SizedBox(height: 6),
                  Text(
                    'These accounts are invented and the app never goes '
                    'online. Choose what happens on the next refresh.',
                    style: text.bodyMedium,
                  ),
                ],
              ),
            ),
            ListTile(
              contentPadding: const EdgeInsets.symmetric(horizontal: 24),
              title: Text('Banking demo', style: text.titleMedium),
              subtitle: const Text('Try transfers, beneficiaries and cards.'),
              onTap: () => openDemoBank(context),
            ),
            if (enable != null)
              ListTile(
                contentPadding: const EdgeInsets.symmetric(horizontal: 24),
                title: Text('Protect with biometrics', style: text.titleMedium),
                subtitle: const Text(
                  'Save balances and payments encrypted on this phone. Lock when you leave the app.',
                ),
                onTap: () {
                  Navigator.pop(context);
                  enable!();
                },
              ),
            for (final (outcome, label) in const [
              (DemoOutcome.works, 'When the bank answers'),
              (DemoOutcome.unavailable, 'When the bank is down'),
              (DemoOutcome.signInRequired, 'When the session has expired'),
            ])
              ListTile(
                contentPadding: const EdgeInsets.symmetric(horizontal: 24),
                title: Text(label, style: text.bodyLarge),
                onTap: () => Navigator.pop(context, outcome),
              ),
            const SizedBox(height: 12),
          ],
        ),
      ),
    );
  }
}
