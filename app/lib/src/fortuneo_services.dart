import 'package:flutter/material.dart';

import 'account.dart';
import 'engine.dart';
import 'format.dart';
import 'model.dart';
import 'services.dart';
import 'theme.dart';

class FortuneoServices extends StatefulWidget {
  const FortuneoServices(this.account, this.reader, {super.key});
  final Account account;
  final FortuneoReader reader;

  @override
  State<FortuneoServices> createState() => _FortuneoServicesState();
}

class _FortuneoServicesState extends State<FortuneoServices> {
  Directory? directory;
  int? selected;
  int? recipient;
  List<TransferLimit>? limits;
  bool? active;
  bool busy = false;
  String? error;
  String filter = '';
  String amount = '';

  Future<void> read<T>(Future<T> Function() task, ValueChanged<T> apply) async {
    if (busy) return;
    setState(() {
      busy = true;
      error = null;
    });
    try {
      final result = await widget.account.service(task);
      if (mounted) setState(() => apply(result));
    } on Problem catch (e) {
      if (mounted) setState(() => error = e.message);
    } catch (_) {
      if (mounted) setState(() => error = 'Could not read Fortuneo services.');
    } finally {
      if (mounted) setState(() => busy = false);
    }
  }

  void clearSelection() {
    recipient = null;
    limits = null;
    amount = '';
    filter = '';
    error = null;
  }

  void load() {
    setState(() {
      directory = null;
      selected = null;
      clearSelection();
    });
    read(widget.reader.directory, (result) {
      directory = result;
      if (result.sources.length == 1) selected = 0;
    });
  }

  void choose(int target) {
    setState(() {
      clearSelection();
      recipient = target;
    });
    final query = LimitQuery(directory!.version, selected!, target);
    read(() => widget.reader.limits(query), (result) => limits = result);
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final account = widget.account;
    final signedIn = widget.reader.signedInAt != null;
    final current =
        account.displayed?.product == 'current' &&
        widget.reader.lastReadAt != null;
    return Scaffold(
      backgroundColor: theme.colorScheme.surface,
      appBar: AppBar(title: const Text('Fortuneo')),
      body: SafeArea(
        child: Column(
          children: [
            if (busy) const LinearProgressIndicator(),
            if (error != null)
              Padding(
                padding: const EdgeInsets.all(14),
                child: Semantics(
                  liveRegion: true,
                  child: Text(
                    error!,
                    style: TextStyle(color: theme.colorScheme.error),
                  ),
                ),
              ),
            Expanded(
              child: ListView(
                padding: const EdgeInsets.fromLTRB(20, 12, 20, 36),
                children: [
                  Text('Transfers', style: theme.textTheme.headlineSmall),
                  const SizedBox(height: 6),
                  const Text(
                    'Check beneficiaries and limits. You can’t send money or change account details here.',
                  ),
                  const SizedBox(height: 16),
                  if (signedIn) ...[
                    OutlinedButton.icon(
                      icon: const Icon(Icons.people_outline),
                      onPressed: busy ? null : load,
                      label: Text(
                        directory == null
                            ? 'Load accounts and beneficiaries'
                            : 'Reload accounts and beneficiaries',
                      ),
                    ),
                    if (directory case final data?) ...directoryView(data),
                    if (current) ...[
                      const Divider(height: 36),
                      Text('Card status', style: theme.textTheme.titleLarge),
                      const Text(
                        'For the current account selected on the balance screen.',
                      ),
                      const SizedBox(height: 8),
                      if (active != null)
                        Text(
                          active!
                              ? 'Active card on file'
                              : 'No active card on file',
                          style: theme.textTheme.titleMedium,
                        ),
                      OutlinedButton.icon(
                        onPressed: busy
                            ? null
                            : () {
                                setState(() => active = null);
                                read(
                                  () => widget.reader.activeCard(
                                    account.selected,
                                  ),
                                  (result) => active = result,
                                );
                              },
                        icon: const Icon(Icons.credit_card),
                        label: const Text('Check card status'),
                      ),
                    ],
                  ] else
                    const Text('Return to the account and sign in again.'),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }

  List<Widget> directoryView(Directory data) {
    if (data.sources.isEmpty) {
      return [const Text('Fortuneo returned no transfer accounts.')];
    }
    final source = selected == null ? null : data.sources[selected!];
    final matches = source?.recipients.indexed.where(
      (row) => row.$2.toLowerCase().contains(filter.toLowerCase()),
    );
    return [
      const SizedBox(height: 16),
      DropdownButtonFormField<int>(
        key: ValueKey(data.version),
        initialValue: selected,
        isExpanded: true,
        decoration: const InputDecoration(
          labelText: 'Debit account',
          border: OutlineInputBorder(),
        ),
        items: [
          for (final (index, row) in data.sources.indexed)
            DropdownMenuItem(
              value: index,
              child: Text(row.label, overflow: TextOverflow.ellipsis),
            ),
        ],
        onChanged: busy
            ? null
            : (value) => setState(() {
                selected = value;
                clearSelection();
              }),
      ),
      if (source != null) ...[
        const SizedBox(height: 14),
        if (source.recipients.isEmpty)
          const Text('No recipients for this account.')
        else if (recipient == null) ...[
          TextField(
            key: ValueKey('search-$selected'),
            autocorrect: false,
            enableSuggestions: false,
            decoration: const InputDecoration(
              labelText: 'Find a recipient',
              prefixIcon: Icon(Icons.search),
            ),
            onChanged: (v) => setState(() => filter = v.trim()),
          ),
          if (matches!.isEmpty) const Text('No matching recipient.'),
          for (final (index, label) in matches)
            ListTile(
              contentPadding: EdgeInsets.zero,
              title: Text(label),
              trailing: const Icon(Icons.chevron_right),
              onTap: busy ? null : () => choose(index),
            ),
        ] else ...[
          ListTile(
            contentPadding: EdgeInsets.zero,
            title: Text(source.recipients[recipient!]),
            subtitle: const Text('Recipient'),
            trailing: TextButton(
              onPressed: busy ? null : () => setState(clearSelection),
              child: const Text('Change'),
            ),
          ),
          if (limits case final rows?) ...limitView(rows),
        ],
      ],
    ];
  }

  List<Widget> limitView(List<TransferLimit> rows) {
    if (rows.isEmpty) {
      return [
        const Text('Fortuneo returned no supported limits for this pair.'),
      ];
    }
    final cents = euroCents(amount);
    final theme = Theme.of(context);
    String currency(int n) => money(n, 'EUR', 2);
    return [
      TextField(
        keyboardType: const TextInputType.numberWithOptions(decimal: true),
        onChanged: (text) => setState(() => amount = text),
        decoration: InputDecoration(
          labelText: 'Check an amount',
          suffixText: 'EUR',
          errorText: amount.isNotEmpty && cents == null
              ? 'Enter a positive amount with up to two decimals.'
              : null,
          border: const OutlineInputBorder(),
        ),
      ),
      const SizedBox(height: 12),
      for (final limit in rows)
        Card(
          margin: const EdgeInsets.symmetric(vertical: 4),
          child: Padding(
            padding: const EdgeInsets.all(14),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(limit.label, style: theme.textTheme.titleMedium),
                if (limit.minimum case final min?)
                  Text('Minimum ${currency(min)}'),
                if (limit.maximum case final max?)
                  Text('Maximum ${currency(max)}'),
                if (limit.check(cents) case final status?)
                  Text(
                    status,
                    style: theme.textTheme.labelLarge?.copyWith(
                      color: Hoard.of(context).quiet,
                    ),
                  ),
              ],
            ),
          ),
        ),
      const SizedBox(height: 10),
      const Text(
        'The amount stays on this phone. Limits can change. Only Fortuneo can confirm a transfer.',
      ),
    ];
  }
}
