import 'package:flutter/material.dart';

import 'account.dart';
import 'engine.dart';
import 'dragon.dart';
import 'format.dart';
import 'model.dart';
import 'services.dart';
import 'theme.dart';
import 'workflow.dart';
import 'operation.dart';

enum FortuneoSection {
  transfers('Transfers', Icons.swap_horiz),
  beneficiaries('Beneficiaries', Icons.people_outline),
  cards('Cards', Icons.credit_card),
  cardList('My cards', Icons.credit_card_rounded, ReportKind.cards),
  virtual('Virtual cards', Icons.add_card_outlined, ReportKind.virtualCards),
  purchases(
    'Virtual card activity',
    Icons.receipt_long_outlined,
    ReportKind.virtualActivity,
  ),
  alerts('Bank alerts', Icons.notifications_none_rounded, ReportKind.alerts),
  forecast('Forecast', Icons.event_note_outlined, ReportKind.forecast),
  details(
    'Account details',
    Icons.account_balance_outlined,
    ReportKind.accounts,
  ),
  messages('Message subjects', Icons.mail_outline_rounded, ReportKind.messages),
  requests('Service requests', Icons.inbox_outlined, ReportKind.requests);

  const FortuneoSection(this.title, this.icon, [this.report]);
  final ReportKind? report;
  final String title;
  final IconData icon;
}

class ServiceMenu extends StatelessWidget {
  const ServiceMenu(this.account, this.bank, {super.key});
  final Account account;
  final FortuneoReader bank;
  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    void open(FortuneoSection section) => Navigator.push<void>(
      context,
      MaterialPageRoute(
        builder: (_) => FortuneoServices(account, bank, section),
      ),
    );
    Future<void> more() async {
      final section = await showModalBottomSheet<Object>(
        context: context,
        useSafeArea: true,
        isScrollControlled: true,
        builder: (ctx) => SafeArea(
          child: SingleChildScrollView(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Padding(
                  padding: const EdgeInsets.fromLTRB(22, 0, 22, 12),
                  child: Text(
                    'Fortuneo services',
                    style: theme.textTheme.headlineSmall,
                  ),
                ),
                ListTile(
                  contentPadding: const EdgeInsets.symmetric(horizontal: 24),
                  leading: Icon(
                    Icons.fact_check_outlined,
                    color: theme.colorScheme.primary,
                  ),
                  title: Text(Operation.status.title),
                  trailing: const Icon(Icons.chevron_right),
                  onTap: () => Navigator.pop(ctx, Operation.status),
                ),
                for (final s in FortuneoSection.values.skip(3))
                  ListTile(
                    contentPadding: const EdgeInsets.symmetric(horizontal: 24),
                    leading: Icon(s.icon, color: theme.colorScheme.primary),
                    title: Text(s.title),
                    trailing: const Icon(Icons.chevron_right),
                    onTap: () => Navigator.pop(ctx, s),
                  ),
                const Divider(),
                for (final t in BankTask.values.where(
                  (t) => !const {
                    BankTask.upcoming,
                    BankTask.authorizations,
                    BankTask.deferred,
                    BankTask.holds,
                  }.contains(t),
                ))
                  ListTile(
                    contentPadding: const EdgeInsets.symmetric(horizontal: 24),
                    leading: Icon(t.icon, color: theme.colorScheme.primary),
                    title: Text(t.title),
                    trailing: const Icon(Icons.chevron_right),
                    onTap: () => Navigator.pop(ctx, t),
                  ),
                const SizedBox(height: 12),
              ],
            ),
          ),
        ),
      );
      if (!context.mounted) return;
      if (section is Operation) {
        Navigator.push<void>(
          context,
          MaterialPageRoute(
            builder: (_) => OperationPage(account, bank, section),
          ),
        );
      }
      if (section is FortuneoSection) open(section);
      if (section is BankTask) openTask(context, account, bank, section);
    }

    return Padding(
      padding: const EdgeInsets.fromLTRB(8, 0, 8, 18),
      child: LayoutBuilder(
        builder: (context, bounds) {
          final columns =
              (bounds.maxWidth / MediaQuery.textScalerOf(context).scale(91))
                  .floor()
                  .clamp(1, 4);
          final count = columns == 3 ? 2 : columns;
          return Wrap(
            alignment: WrapAlignment.center,
            runSpacing: 10,
            children: [
              for (final item in [...FortuneoSection.values.take(3), null])
                SizedBox(
                  width: bounds.maxWidth / count,
                  child: InkWell(
                    borderRadius: BorderRadius.circular(14),
                    onTap: account.busy
                        ? null
                        : item == null
                        ? more
                        : () => open(item),
                    child: Column(
                      children: [
                        Container(
                          width: 48,
                          height: 48,
                          decoration: BoxDecoration(
                            color: Hoard.butter.withValues(alpha: .13),
                            shape: BoxShape.circle,
                          ),
                          child: Icon(
                            item?.icon ?? Icons.more_horiz,
                            color: Hoard.butter,
                            size: 24,
                          ),
                        ),
                        const SizedBox(height: 6),
                        Text(
                          item?.title ?? 'More',
                          style: theme.textTheme.bodyMedium?.copyWith(
                            color: Hoard.butter,
                            fontWeight: FontWeight.w600,
                            fontSize: 13,
                          ),
                          textAlign: TextAlign.center,
                        ),
                      ],
                    ),
                  ),
                ),
            ],
          );
        },
      ),
    );
  }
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
  Json? verification;
  List<ReportRow>? report;
  bool busy = false;
  String? error;
  String filter = '';
  String amount = '';
  final reportSearch = TextEditingController();

  @override
  void dispose() {
    reportSearch.dispose();
    super.dispose();
  }

  bool matchesReport(ReportRow row) {
    if (filter.isEmpty) return true;
    bool matches(String value) => value.toLowerCase().contains(filter);
    return matches(row.title) ||
        matches(row.ending ?? '') ||
        row.fields.any(
          (field) =>
              matches(field.$1) ||
              matches(field.$2) ||
              matches(bankDate(field.$2)),
        ) ||
        row.amounts.any(
          (amount) =>
              matches(amount.$1) ||
              matchesAmount(money(amount.$2, 'EUR', 2), filter),
        );
  }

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
    verification = null;
    recipient = null;
    limits = null;
    amount = '';
    filter = '';
    error = null;
  }

  bool get cards => widget.section == FortuneoSection.cards;
  bool get requiresCurrent =>
      cards || widget.section == FortuneoSection.forecast;
  bool get current =>
      widget.account.displayed?.product == 'current' &&
      widget.reader.lastReadAt == widget.account.reading?.receivedAt;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted &&
          !widget.account.needsSignIn &&
          (!requiresCurrent || current)) {
        load();
      }
    });
  }

  void load() {
    if (widget.section.report case final kind?) {
      reportSearch.clear();
      setState(() {
        filter = '';
        report = null;
      });
      read(
        () => widget.reader.report(kind, widget.account.selected),
        (result) => report = result,
      );
      return;
    }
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

  Future<void> replaceName(Json correction) async {
    final accepted = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        scrollable: true,
        title: const Text('Replace beneficiary name?'),
        content: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(correction['iban']! as String),
            const SizedBox(height: 16),
            const Text('Current name'),
            Text(
              correction['previous']! as String,
              style: Theme.of(ctx).textTheme.titleMedium,
            ),
            const SizedBox(height: 12),
            const Text('Name suggested by Fortuneo'),
            Text(
              correction['suggested']! as String,
              style: Theme.of(ctx).textTheme.titleMedium,
            ),
            const SizedBox(height: 16),
            const Text(
              'This updates the saved beneficiary. No money will move.',
            ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx, false),
            child: const Text('Cancel'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(ctx, true),
            child: const Text('Replace name'),
          ),
        ],
      ),
    );
    if (!mounted ||
        accepted != true ||
        busy ||
        verification?['correction'] != correction ||
        WidgetsBinding.instance.lifecycleState != AppLifecycleState.resumed) {
      return;
    }
    setState(() {
      directory = null;
      selected = null;
      clearSelection();
    });
    await read(
      () => widget.reader.action({
        'op': 'replace_beneficiary_name',
        'review': correction['review'],
      }),
      (response) {
        ScaffoldMessenger.of(
          context,
        ).showSnackBar(SnackBar(content: Text(response['result']! as String)));
      },
    );
    if (mounted && error == null) load();
  }

  Future<void> purchases(ReportRow row) async {
    Json? data;
    await read(
      () => widget.reader.action({
        'op': 'card_purchases',
        'selection': row.purchases,
      }),
      (value) => data = value,
    );
    if (!mounted ||
        data == null ||
        ModalRoute.of(context)?.isCurrent != true ||
        WidgetsBinding.instance.lifecycleState != AppLifecycleState.resumed) {
      return;
    }
    final suffix = row.ending;
    await showCardPurchases(
      context,
      suffix == null ? 'Card purchases' : 'Virtual card · •••• $suffix',
      data!,
    );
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
            if (cards) ...[
              for (final section in [
                FortuneoSection.cardList,
                FortuneoSection.virtual,
                FortuneoSection.purchases,
              ])
                ListTile(
                  contentPadding: EdgeInsets.zero,
                  leading: Icon(section.icon, color: theme.colorScheme.primary),
                  title: Text(section.title),
                  trailing: const Icon(Icons.chevron_right),
                  onTap: busy
                      ? null
                      : () async {
                          await Navigator.push<void>(
                            context,
                            MaterialPageRoute(
                              builder: (_) => FortuneoServices(
                                widget.account,
                                widget.reader,
                                section,
                              ),
                            ),
                          );
                          if (mounted) setState(() {});
                        },
                ),
              const Divider(height: 30),
            ],
            if (!widget.account.needsSignIn &&
                !busy &&
                ((cards && active == true) ||
                    widget.section == FortuneoSection.virtual))
              FilledButton.icon(
                onPressed: () => Navigator.push<void>(
                  context,
                  MaterialPageRoute(
                    builder: (_) => OperationPage(
                      widget.account,
                      widget.reader,
                      Operation.card,
                    ),
                  ),
                ),
                icon: const Icon(Icons.add_card),
                label: Text(Operation.card.title),
              ),
            if (widget.account.needsSignIn)
              const Text('Return to the account and sign in to Fortuneo.')
            else if (requiresCurrent && !current)
              const Text(
                'Select a current account and refresh its balance first.',
              )
            else ...[
              if (widget.section == FortuneoSection.messages)
                const Text('Up to 100 message subjects from Fortuneo.'),
              if (widget.section.report == null)
                Text(switch (widget.section) {
                  FortuneoSection.cards =>
                    'Card status for the selected current account',
                  FortuneoSection.transfers =>
                    'Choose a recipient to check limits. Available transfer types depend on the selected pair and Fortuneo approval.',
                  FortuneoSection.beneficiaries =>
                    'Choose a debit account to see its recipients.',
                  _ => throw StateError('Unknown section'),
                }, style: theme.textTheme.titleMedium),
              const SizedBox(height: 16),
              if (busy) ...[
                const LinearProgressIndicator(),
                const SizedBox(height: 8),
                Text(
                  widget.section.report != null
                      ? 'Loading ${widget.section.title.toLowerCase()}…'
                      : cards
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
                        : widget.section.report != null
                        ? 'Refresh'
                        : cards
                        ? 'Refresh card status'
                        : 'Reload beneficiaries',
                  ),
                ),
              if (!busy)
                for (final task in switch (widget.section) {
                  FortuneoSection.forecast => [
                    BankTask.upcoming,
                    BankTask.authorizations,
                    BankTask.deferred,
                    BankTask.holds,
                  ],
                  FortuneoSection.cards => [
                    BankTask.region,
                    BankTask.limits,
                    BankTask.contactless,
                    BankTask.online,
                    BankTask.thresholds,
                    BankTask.authorizations,
                    BankTask.deferred,
                  ],
                  FortuneoSection.virtual => [BankTask.manage],
                  FortuneoSection.transfers => [
                    BankTask.orders,
                    BankTask.upcoming,
                  ],
                  FortuneoSection.beneficiaries => [
                    BankTask.payees,
                    BankTask.external,
                  ],
                  FortuneoSection.alerts => [
                    BankTask.thresholds,
                    BankTask.subscriptions,
                  ],
                  FortuneoSection.messages => [
                    BankTask.inbox,
                    BankTask.contact,
                  ],
                  FortuneoSection.requests => [BankTask.requests],
                  _ => <BankTask>[],
                })
                  TextButton.icon(
                    onPressed: () async {
                      await openTask(
                        context,
                        widget.account,
                        widget.reader,
                        task,
                      );
                      if (mounted &&
                          !widget.account.needsSignIn &&
                          (task == BankTask.payees ||
                              task == BankTask.manage ||
                              task == BankTask.thresholds ||
                              task == BankTask.requests)) {
                        load();
                      }
                    },
                    icon: Icon(task.icon),
                    label: Text(
                      cards && task == BankTask.thresholds
                          ? 'Card alerts'
                          : task.title,
                    ),
                  ),
              if (directory case final data?) ...directoryView(data),
              if (report case final rows?) ...[
                if (rows.isEmpty)
                  Padding(
                    padding: const EdgeInsets.only(top: 24),
                    child: Text(
                      'Fortuneo returned no entries.',
                      style: theme.textTheme.bodyLarge,
                    ),
                  ),
                if (rows.length > 1) ...[
                  const SizedBox(height: 12),
                  TextField(
                    controller: reportSearch,
                    enableIMEPersonalizedLearning: false,
                    enableSuggestions: false,
                    autocorrect: false,
                    decoration: InputDecoration(
                      labelText: 'Search ${widget.section.title.toLowerCase()}',
                      prefixIcon: const Icon(Icons.search),
                      suffixIcon: filter.isEmpty
                          ? null
                          : IconButton(
                              tooltip: 'Clear search',
                              icon: const Icon(Icons.close),
                              onPressed: () {
                                reportSearch.clear();
                                setState(() => filter = '');
                              },
                            ),
                    ),
                    onChanged: (v) =>
                        setState(() => filter = v.trim().toLowerCase()),
                  ),
                  if (filter.isNotEmpty && !rows.any(matchesReport))
                    const Padding(
                      padding: EdgeInsets.only(top: 18),
                      child: Text('No matching entries.'),
                    ),
                ],
                for (final row in rows.where(matchesReport))
                  _ReportEntry(
                    row,
                    onPurchases: busy || row.purchases == null
                        ? null
                        : () => purchases(row),
                    plastic:
                        widget.section == FortuneoSection.virtual ||
                        widget.section == FortuneoSection.cardList,
                  ),
              ],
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
      (row) => row.$2.matches(filter),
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
        if (source.balance case final balance?)
          Padding(
            padding: const EdgeInsets.only(bottom: 12),
            child: Text(
              'Balance · ${money(balance, "EUR", 2)}',
              style: Theme.of(context).textTheme.titleMedium,
            ),
          ),
        if (source.recipients.isEmpty)
          Text(
            data.partial
                ? 'No recipients could be displayed for this account.'
                : 'No recipients for this account.',
          )
        else if (recipient == null) ...[
          TextField(
            key: ValueKey('search-$selected'),
            enableIMEPersonalizedLearning: false,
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
              leading: entry.ownAccount
                  ? const Icon(Icons.account_balance_outlined)
                  : entry.active == null
                  ? null
                  : Icon(
                      entry.active!
                          ? Icons.verified_outlined
                          : Icons.schedule_rounded,
                      semanticLabel: entry.active! ? 'Active' : 'Inactive',
                    ),
              subtitle: Text(
                [
                  if (entry.ownAccount) 'Fortuneo account',
                  if (entry.active case final state?)
                    state ? 'Active' : 'Inactive',
                  if (entry.active != true) ?entry.activationLabel,
                  entry.canCheckLimits
                      ? 'Check transfer limits'
                      : 'Limits unavailable',
                ].join(' · '),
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
            subtitle: Text(
              source.recipients[recipient!].ownAccount
                  ? 'Between your Fortuneo accounts'
                  : 'Recipient',
            ),
            trailing: TextButton(
              onPressed: busy ? null : () => setState(clearSelection),
              child: const Text('Change'),
            ),
          ),
          ...recipientDetails(source.recipients[recipient!]),
          if (source.recipients[recipient!].canTransfer &&
              limits?.any((v) => !v.inactive && (v.maximum ?? 0) > 0) == true)
            FilledButton.icon(
              onPressed: busy
                  ? null
                  : () => Navigator.push<void>(
                      context,
                      MaterialPageRoute(
                        builder: (_) => OperationPage(
                          widget.account,
                          widget.reader,
                          Operation.transfer,
                          limits: limits!,
                          pair: {
                            'version': data.version,
                            'source': selected,
                            'target': recipient,
                          },
                          recipient: source.recipients[recipient!].label,
                          amount: amount,
                        ),
                      ),
                    ),
              icon: const Icon(Icons.swap_horiz),
              label: Text(Operation.transfer.title),
            ),
          if (limits case final rows?) ...limitView(rows),
          const SizedBox(height: 12),
          if (source.recipients[recipient!].ownAccount)
            const Text(
              'Fortuneo account ownership and limits will be checked again before submission.',
            )
          else
            OutlinedButton.icon(
              icon: const Icon(Icons.verified_user_outlined),
              label: const Text("Check beneficiary name"),
              onPressed: busy
                  ? null
                  : () {
                      setState(() => verification = null);
                      read(
                        () => widget.reader.action({
                          'op': 'verify',
                          'version': data.version,
                          'source': selected,
                          'target': recipient,
                        }),
                        (result) => verification = result,
                      );
                    },
            ),
          if (verification case final check?) ...[
            ListTile(
              title: Text(check['title']! as String),
              subtitle: Text(check['text']! as String),
            ),
            if (check['correction'] case final Json correction)
              FilledButton.tonalIcon(
                icon: const Icon(Icons.person_outline),
                label: const Text('Review suggested name'),
                onPressed: busy ? null : () => replaceName(correction),
              ),
          ],
        ],
      ],
    ];
  }

  List<Widget> recipientDetails(Recipient entry) => [
    for (final (name, value) in [
      ('Account holder', entry.owner),
      ('Personal label', entry.nickname),
      ('BIC', entry.bic),
    ])
      if (value != null)
        Padding(
          padding: const EdgeInsets.only(bottom: 6),
          child: Wrap(
            alignment: WrapAlignment.spaceBetween,
            spacing: 12,
            children: [
              Text(name, style: TextStyle(color: Hoard.of(context).quiet)),
              Text(value, style: Theme.of(context).textTheme.titleSmall),
            ],
          ),
        ),
    if (entry.activationLabel case final date?)
      Padding(padding: const EdgeInsets.only(bottom: 12), child: Text(date)),
  ];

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
          suffixText: '€',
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
                if (limit.message case final notice?)
                  Padding(
                    padding: const EdgeInsets.symmetric(vertical: 6),
                    child: Text(notice),
                  ),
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

class _ReportEntry extends StatelessWidget {
  const _ReportEntry(this.row, {required this.plastic, this.onPurchases});
  final VoidCallback? onPurchases;
  final ReportRow row;
  final bool plastic;
  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final name = row.ending == null
        ? row.title
        : '${row.title}  •••• ${row.ending}';
    return Padding(
      padding: const EdgeInsets.only(top: 22),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (plastic)
            Container(
              clipBehavior: Clip.antiAlias,
              decoration: BoxDecoration(
                color: Hoard.of(context).lagoon,
                borderRadius: BorderRadius.circular(22),
              ),
              child: Stack(
                children: [
                  const Positioned(
                    right: -60,
                    top: -36,
                    width: 230,
                    height: 230,
                    child: Engraving(),
                  ),
                  Padding(
                    padding: const EdgeInsets.all(22),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          row.title,
                          style: theme.textTheme.titleLarge?.copyWith(
                            color: Hoard.butter,
                          ),
                        ),
                        const SizedBox(height: 44),
                        if (row.ending case final last?)
                          Text(
                            '••••  $last',
                            style: theme.textTheme.headlineSmall?.copyWith(
                              color: Hoard.gold,
                            ),
                          ),
                      ],
                    ),
                  ),
                ],
              ),
            )
          else
            Text(name, style: theme.textTheme.titleLarge),
          const SizedBox(height: 10),
          for (final (label, value) in [
            ...row.amounts.map((pair) => (pair.$1, money(pair.$2, 'EUR', 2))),
            for (final (label, value) in row.fields) (label, bankDate(value)),
          ])
            Padding(
              padding: const EdgeInsets.symmetric(vertical: 8),
              child: Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Expanded(
                    child: Text(
                      label,
                      style: theme.textTheme.bodyMedium?.copyWith(
                        color: Hoard.of(context).quiet,
                      ),
                    ),
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Text(
                      value,
                      textAlign: TextAlign.end,
                      style: theme.textTheme.titleMedium,
                    ),
                  ),
                ],
              ),
            ),
          if (row.purchases != null)
            OutlinedButton.icon(
              onPressed: onPurchases,
              icon: const Icon(Icons.receipt_long_outlined),
              label: const Text('Card purchases'),
            ),
          const Divider(height: 14),
        ],
      ),
    );
  }
}
