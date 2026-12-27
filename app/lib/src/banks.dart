import 'package:flutter/material.dart';

import 'dragon.dart';
import 'engine.dart';
import 'format.dart';
import 'home.dart';
import 'protection.dart';
import 'theme.dart';

class BankPicker extends StatefulWidget {
  const BankPicker({required this.access, required this.banks, super.key});

  final Access access;
  final List<BankReader> banks;

  @override
  State<BankPicker> createState() => _BankPickerState();
}

class _BankPickerState extends State<BankPicker> {
  BankReader? selected;

  void back() => setState(() => selected = null);

  @override
  Widget build(BuildContext context) {
    if (selected case final bank?) {
      return PopScope(
        canPop: false,
        onPopInvokedWithResult: (popped, _) {
          if (!popped) back();
        },
        child: Home(access: widget.access, bank: bank, onBack: back),
      );
    }
    final theme = Theme.of(context);
    return Scaffold(
      body: SafeArea(
        child: Align(
          alignment: Alignment.topCenter,
          child: ConstrainedBox(
            constraints: const BoxConstraints(maxWidth: 620),
            child: ListView(
              padding: const EdgeInsets.all(24),
              children: [
                Row(
                  children: [
                    Expanded(
                      child: Text(
                        "Hoardling",
                        style: theme.textTheme.titleLarge?.copyWith(
                          color: Hoard.butter,
                        ),
                      ),
                    ),
                    TextButton.icon(
                      icon: const Icon(Icons.lock_outline_rounded, size: 18),
                      onPressed: widget.access.lock,
                      style: TextButton.styleFrom(
                        foregroundColor: Hoard.butter,
                      ),
                      label: const Text('Lock'),
                    ),
                  ],
                ),
                const Padding(
                  padding: EdgeInsets.symmetric(vertical: 30),
                  child: Center(child: Dragon(busy: false, size: 205)),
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
                    elevation: 0,
                    shape: RoundedRectangleBorder(
                      borderRadius: BorderRadius.circular(20),
                    ),
                    color: theme.colorScheme.surface,
                    clipBehavior: Clip.antiAlias,
                    margin: const EdgeInsets.only(bottom: 12),
                    child: ListTile(
                      contentPadding: const EdgeInsets.symmetric(
                        horizontal: 20,
                        vertical: 16,
                      ),
                      leading: CircleAvatar(
                        radius: 24,
                        backgroundColor:
                            theme.colorScheme.surfaceContainerHighest,
                        child: Icon(
                          Icons.account_balance_outlined,
                          color: theme.colorScheme.primary,
                        ),
                      ),
                      title: Text(
                        bank.choice.name,
                        style: theme.textTheme.titleLarge,
                      ),
                      subtitle: Text(switch (widget.access.saved(
                        bank.choice.id,
                      )) {
                        final saved? =>
                          'Saved ${readAt(saved.receivedAt, DateTime.now())}',
                        null => 'Accounts and activity',
                      }),
                      trailing: const Icon(Icons.chevron_right),
                      onTap: () => setState(() => selected = bank),
                    ),
                  ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
