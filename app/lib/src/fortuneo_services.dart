import 'package:flutter/material.dart';

import 'account.dart';
import 'engine.dart';
import 'format.dart';
import 'model.dart';
import 'services.dart';
import 'theme.dart';

enum FortuneoSection {
  transfers('Transfers', Icons.swap_horiz),
  beneficiaries('Beneficiaries', Icons.people_outline),
  cards('Cards', Icons.credit_card);

  const FortuneoSection(this.title, this.icon);
  final String title;
  final IconData icon;
}

class FortuneoServices extends StatefulWidget {
  const FortuneoServices(this.account, this.reader, this.section, {super.key});
  final FortuneoSection section;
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

  bool get cards => widget.section == FortuneoSection.cards;
  bool get current =>
      widget.account.displayed?.product == 'current' &&
      widget.reader.lastReadAt == widget.account.reading?.receivedAt;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted && !widget.account.needsSignIn && (!cards || current)) load();
    });
  }

  void load() {
    if (cards) {
      setState(() => active = null);
      read(
        () => widget.reader.activeCard(widget.account.selected),
        (result) => active = result,
      );
      return;
    }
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
    return Scaffold(
      backgroundColor: theme.colorScheme.surface,
      appBar: AppBar(title: Text(widget.section.title)),
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.fromLTRB(20, 12, 20, 36),
          children: [
            if (widget.account.needsSignIn)
              const Text('Return to the account and sign in to Fortuneo.')
            else if (cards && !current)
              const Text(
                'Select a current account and refresh its balance to check card status.',
              )
            else ...[
              Text(switch (widget.section) {
                FortuneoSection.cards =>
                  'Card status for the selected current account',
                FortuneoSection.transfers =>
                  'Choose a recipient to check standard, instant and scheduled transfer limits. Sending money is unavailable.',
                FortuneoSection.beneficiaries =>
                  'Recipients by debit account. Editing beneficiaries is unavailable.',
              }, style: theme.textTheme.titleMedium),
              const SizedBox(height: 16),
              if (busy) ...[
                const LinearProgressIndicator(),
                const SizedBox(height: 8),
                Text(
                  cards
                      ? 'Checking card status…'
                      : recipient == null
                      ? 'Loading beneficiaries…'
                      : 'Checking limits…',
                ),
              ],
              if (active case final status?)
                Semantics(
                  liveRegion: true,
                  child: ListTile(
                    contentPadding: EdgeInsets.zero,
                    leading: Icon(
                      status ? Icons.credit_card : Icons.credit_card_off,
                    ),
                    title: Text(
                      status ? 'Active card on file' : 'No active card on file',
                    ),
                  ),
                ),
              if (error case final message?)
                Semantics(
                  liveRegion: true,
                  child: Text(
                    message,
                    style: TextStyle(color: theme.colorScheme.error),
                  ),
                ),
              if (!busy)
                OutlinedButton.icon(
                  onPressed: load,
                  icon: const Icon(Icons.refresh),
                  label: Text(
                    error != null && recipient == null
                        ? 'Retry'
                        : cards
                        ? 'Refresh card status'
                        : 'Reload beneficiaries',
                  ),
                ),
              if (directory case final data?) ...directoryView(data),
            ],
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
      (row) => row.$2.label.toLowerCase().contains(filter.toLowerCase()),
    );
    return [
      const SizedBox(height: 16),
      if (data.partial)
        const Text(
          'Some entries or limits were unavailable. This list may be incomplete.',
        ),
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
          Text(
            data.partial
                ? 'No recipients could be displayed for this account.'
                : 'No recipients for this account.',
          )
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
          for (final (index, entry) in matches)
            ListTile(
              contentPadding: EdgeInsets.zero,
              title: Text(entry.label),
              subtitle: Text(
                entry.canCheckLimits
                    ? 'Check transfer limits'
                    : 'Limits unavailable',
              ),
              trailing: entry.canCheckLimits
                  ? const Icon(Icons.chevron_right)
                  : null,
              onTap: busy || !entry.canCheckLimits ? null : () => choose(index),
            ),
        ] else ...[
          ListTile(
            contentPadding: EdgeInsets.zero,
            title: Text(source.recipients[recipient!].label),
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
