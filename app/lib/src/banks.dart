import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'actions/workspace.dart';

import 'dragon.dart';
import 'engine.dart';
import 'format.dart';
import 'home.dart';
import 'protection.dart';
import 'theme.dart';

class BankPicker extends StatefulWidget {
  const BankPicker({
    required this.engine,
    required this.access,
    required this.banks,
    super.key,
  });

  final Engine engine;
  final Access access;
  final List<BankReader> banks;

  @override
  State<BankPicker> createState() => _BankPickerState();
}

class _BankPickerState extends State<BankPicker> {
  BankReader? selected;

  Future<void> openFortuneo() async {
    const channel = MethodChannel('hoardling/fortuneo');
    try {
      await channel.invokeMethod<void>('openCustomerSite');
    } on PlatformException {
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Could not open the Fortuneo customer site.'),
        ),
      );
    }
  }

  void back() => setState(() => selected = null);

  @override
  Widget build(BuildContext context) {
    if (selected case final bank?) {
      return PopScope(
        canPop: false,
        onPopInvokedWithResult: (popped, _) {
          if (!popped) back();
        },
        child: Home(
          engine: widget.engine,
          access: widget.access,
          personal: bank,
          onBack: back,
        ),
      );
    }
    final theme = Theme.of(context);
    return Scaffold(
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.all(24),
          children: [
            Align(
              alignment: Alignment.centerRight,
              child: TextButton(
                onPressed: widget.access.lock,
                style: TextButton.styleFrom(foregroundColor: Hoard.butter),
                child: const Text('Lock'),
              ),
            ),
            const Align(
              alignment: Alignment.centerLeft,
              child: Dragon(busy: false),
            ),
            Text(
              'Choose your bank',
              style: theme.textTheme.headlineSmall?.copyWith(
                color: Hoard.butter,
              ),
            ),
            const SizedBox(height: 20),
            for (final bank in widget.banks)
              Card(
                color: theme.colorScheme.surface,
                clipBehavior: Clip.antiAlias,
                margin: const EdgeInsets.only(bottom: 12),
                child: ListTile(
                  contentPadding: const EdgeInsets.symmetric(
                    horizontal: 20,
                    vertical: 8,
                  ),
                  leading: const Icon(Icons.account_balance_outlined),
                  title: Text(
                    bank.choice.name,
                    style: theme.textTheme.titleLarge,
                  ),
                  subtitle: Text(switch (widget.access.saved(bank.choice.id)) {
                    final saved? =>
                      'Saved ${readAt(saved.receivedAt, DateTime.now())}',
                    null => 'Read only',
                  }),
                  trailing: const Icon(Icons.chevron_right),
                  onTap: () => setState(() => selected = bank),
                ),
              ),
            if (widget.banks.any((b) => b.choice.id == 'fortuneo'))
              ListTile(
                textColor: Hoard.butter,
                iconColor: Hoard.butter,
                leading: const Icon(Icons.open_in_new),
                title: const Text('Open Fortuneo website'),
                subtitle: const Text(
                  'Real transfers and card controls open in your browser. Sign in separately.',
                ),
                onTap: openFortuneo,
              ),
            const Divider(height: 32),
            ListTile(
              textColor: Hoard.butter,
              iconColor: Hoard.gold,
              leading: const Icon(Icons.science_outlined),
              title: const Text('Banking demo'),
              subtitle: const Text(
                'Try transfers, beneficiaries and cards with fictional accounts.',
              ),
              onTap: () => openDemoBank(context),
            ),
          ],
        ),
      ),
    );
  }
}
