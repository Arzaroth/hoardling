import 'dart:async';
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:intl/intl.dart';

import 'account.dart';
import 'dragon.dart';
import 'format.dart';
import 'engine.dart';
import 'fortuneo_services.dart';
import 'model.dart';
import 'theme.dart';

class AccountPage extends StatefulWidget {
  const AccountPage({required this.account, super.key});

  final Account account;

  @override
  State<AccountPage> createState() => _AccountPageState();
}

class _AccountPageState extends State<AccountPage>
    with AutomaticKeepAliveClientMixin {
  @override
  bool get wantKeepAlive => true;

  @override
  Widget build(BuildContext context) {
    super.build(context);
    final sheet = Theme.of(context).colorScheme.surface;
    final account = widget.account;
    return ListenableBuilder(
      listenable: account,
      builder: (context, _) => RefreshIndicator(
        notificationPredicate: (notification) =>
            !account.needsSignIn &&
            defaultScrollNotificationPredicate(notification),
        onRefresh: account.refresh,
        child: CustomScrollView(
          physics: const AlwaysScrollableScrollPhysics(),
          slivers: [
            SliverToBoxAdapter(child: _Header(account)),
            if (account.displayed != null)
              DecoratedSliver(
                decoration: BoxDecoration(
                  color: sheet,
                  borderRadius: const BorderRadius.vertical(
                    top: Radius.circular(28),
                  ),
                ),
                sliver: SliverPadding(
                  padding: const EdgeInsets.only(top: 12),
                  sliver: _History(account.displayed, account),
                ),
              ),
            if (account.displayed != null)
              SliverFillRemaining(
                hasScrollBody: false,
                child: Transform.translate(
                  offset: const Offset(0, -1),
                  child: ColoredBox(
                    color: sheet,
                    child: SizedBox(
                      height: 24 + MediaQuery.paddingOf(context).bottom,
                    ),
                  ),
                ),
              ),
          ],
        ),
      ),
    );
  }
}

class _SessionNotice extends StatefulWidget {
  const _SessionNotice(this.end, {super.key});
  final DateTime end;

  @override
  State<_SessionNotice> createState() => _SessionNoticeState();
}

class _SessionNoticeState extends State<_SessionNotice> {
  Timer? warning;
  Timer? elapsed;
  bool soon = false;
  bool past = false;

  @override
  void initState() {
    super.initState();
    final remaining = widget.end.difference(DateTime.now());
    final delay = remaining - const Duration(minutes: 2);
    soon = delay <= Duration.zero;
    past = remaining <= Duration.zero;
    if (!soon) warning = Timer(delay, () => setState(() => soon = true));
    if (!past) elapsed = Timer(remaining, () => setState(() => past = true));
  }

  @override
  void dispose() {
    warning?.cancel();
    elapsed?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => Semantics(
    liveRegion: soon,
    child: Text(
      past
          ? 'Refresh to check whether Fortuneo needs a new sign-in.'
          : soon
          ? 'Fortuneo may ask you to sign in again soon.'
          : 'Estimated session end · ${DateFormat('HH:mm').format(widget.end)}',
      style: Theme.of(context).textTheme.bodyMedium?.copyWith(
        color: soon ? Hoard.gold : Hoard.of(context).mist,
      ),
    ),
  );
}

class _Header extends StatelessWidget {
  const _Header(this.account);

  final Account account;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final reading = account.displayed;
    final problem = account.problem;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Stack(
          children: [
            if (reading != null)
              Positioned(
                right: -52,
                top: 6,
                width: 200,
                height: 200,
                child: IgnorePointer(
                  child: ShaderMask(
                    blendMode: BlendMode.dstIn,
                    shaderCallback: (bounds) => const LinearGradient(
                      colors: [
                        Colors.transparent,
                        Color(0x55ffffff),
                        Colors.white,
                      ],
                      stops: [0, .34, .72],
                    ).createShader(bounds),
                    child: AnimatedRotation(
                      turns:
                          account.busy &&
                              !MediaQuery.disableAnimationsOf(context)
                          ? .04
                          : 0,
                      duration: const Duration(milliseconds: 480),
                      curve: Curves.easeOutCubic,
                      child: const Engraving(),
                    ),
                  ),
                ),
              ),
            Padding(
              padding: const EdgeInsets.fromLTRB(22, 8, 22, 18),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  if (reading == null) ...[
                    Center(child: Dragon(busy: account.busy, size: 148)),
                    const SizedBox(height: 18),
                    Text(
                      'Your accounts',
                      style: text.headlineSmall?.copyWith(color: Hoard.butter),
                    ),
                  ],
                  if (reading != null) _Accounts(account),
                  if (reading != null)
                    SizedBox(
                      height: MediaQuery.textScalerOf(context).scale(58),
                      child: FittedBox(
                        fit: BoxFit.scaleDown,
                        child: Text(
                          money(
                            reading.balanceMinor,
                            reading.currency,
                            reading.minorDigits,
                          ),
                          style: text.displayLarge,
                        ),
                      ),
                    ),
                  const SizedBox(height: 8),
                  Semantics(
                    liveRegion: true,
                    child: Text(
                      _status(reading, problem),
                      style: text.bodyMedium?.copyWith(
                        color: problem == null
                            ? Hoard.of(context).mist
                            : Hoard.gold,
                      ),
                    ),
                  ),
                  if (reading != null)
                    Text(
                      reading.balanceOnly
                          ? 'Balance only'
                          : reading.cardsAndAtmsOnly
                          ? 'Cards and cash only · activity may be pending'
                          : 'Activity may include pending payments',
                      style: text.bodyMedium?.copyWith(
                        color: Hoard.of(context).mist,
                      ),
                    ),
                  if (account.bank.signedInAt case final signedIn?)
                    Text(
                      "Signed in ${readAt(signedIn, DateTime.now())}${account.bank.usedSms ? ' · SMS' : ''}",
                      style: text.bodyMedium?.copyWith(
                        color: Hoard.of(context).mist,
                      ),
                    ),
                  if (account.bank case FortuneoReader(
                    webSessionEnd: final end?,
                  ) when !account.needsSignIn)
                    _SessionNotice(end, key: ValueKey(end)),
                  const SizedBox(height: 14),
                  Wrap(
                    spacing: 12,
                    crossAxisAlignment: WrapCrossAlignment.center,
                    children: [
                      FilledButton.icon(
                        onPressed: account.busy
                            ? null
                            : account.needsSignIn
                            ? account.connect
                            : account.refresh,
                        style: FilledButton.styleFrom(
                          backgroundColor: Hoard.gold,
                          foregroundColor: Hoard.ink,
                          disabledForegroundColor: Hoard.butter,
                          minimumSize: const Size(100, 48),
                        ),
                        icon: account.busy
                            ? const SizedBox.square(
                                dimension: 18,
                                child: CircularProgressIndicator(
                                  color: Hoard.butter,
                                  strokeWidth: 2,
                                ),
                              )
                            : Icon(
                                account.needsSignIn
                                    ? Icons.key_rounded
                                    : Icons.refresh_rounded,
                                size: 20,
                              ),
                        label: Text(
                          account.busy
                              ? 'Refreshing'
                              : account.needsSignIn
                              ? 'Sign in to ${account.choice.name}'
                              : 'Refresh',
                        ),
                      ),
                      if (account.bank.signedInAt != null)
                        TextButton(
                          onPressed: account.busy ? null : account.signOut,
                          style: TextButton.styleFrom(
                            foregroundColor: Hoard.butter,
                          ),
                          child: const Text("Sign out"),
                        ),
                    ],
                  ),
                ],
              ),
            ),
          ],
        ),
        if (account.bank case final FortuneoReader bank
            when bank.choice.id == 'fortuneo')
          ServiceMenu(account, bank),
      ],
    );
  }

  String _status(Reading? reading, Problem? problem) {
    if (reading == null) {
      return problem?.message ??
          (!account.busy
              ? 'Read your current balance and recent activity. ${account.choice.name} may ask for a sign-in SMS.'
              : 'Reading your account');
    }
    final time = readAt(reading.receivedAt, DateTime.now());
    if (account.restored && account.bank.lastReadAt != reading.receivedAt) {
      return "${problem == null ? '' : '${problem.message} '}Previous sign-in · $time";
    }
    if (account.restored) {
      return "${problem == null ? '' : '${problem.message} '}Saved copy from $time";
    }
    return problem == null
        ? 'Read $time'
        : '${problem.message} This is what we read $time.';
  }
}

class _Accounts extends StatelessWidget {
  const _Accounts(this.account);
  final Account account;

  @override
  Widget build(BuildContext context) {
    final first = account.reading!;
    final entries = [first, ...first.others];
    final style = Theme.of(
      context,
    ).textTheme.titleMedium?.copyWith(color: Hoard.butter);
    if (entries.length == 1) return Text(first.productName, style: style);
    String label(int index) {
      final item = entries[index];
      final same = entries.where((r) => r.product == item.product).toList();
      return same.length == 1
          ? item.productName
          : '${item.productName} ${same.indexOf(item) + 1}';
    }

    return DropdownButtonHideUnderline(
      child: DropdownButton<int>(
        value: account.selected,
        isExpanded: true,
        iconEnabledColor: Hoard.gold,
        onChanged: account.busy ? null : (index) => account.select(index!),
        selectedItemBuilder: (_) => [
          for (final i in entries.asMap().keys)
            Align(
              alignment: Alignment.centerLeft,
              child: Text(
                '${label(i)} · ${i + 1}/${entries.length}',
                style: style,
                overflow: TextOverflow.ellipsis,
              ),
            ),
        ],
        items: [
          for (final (i, entry) in entries.indexed)
            DropdownMenuItem(
              value: i,
              child: Row(
                children: [
                  Expanded(
                    child: Text(label(i), overflow: TextOverflow.ellipsis),
                  ),
                  Text(
                    money(
                      entry.balanceMinor,
                      entry.currency,
                      entry.minorDigits,
                    ),
                  ),
                ],
              ),
            ),
        ],
      ),
    );
  }
}

class _History extends StatefulWidget {
  const _History(this.reading, this.account);
  final Account account;
  final Reading? reading;

  @override
  State<_History> createState() => _HistoryState();
}

class _HistoryState extends State<_History> {
  String? month;
  String? search;

  @override
  void didUpdateWidget(_History oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.reading != widget.reading) {
      month = null;
      search = null;
    }
  }

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final quiet = Hoard.of(context).quiet;
    final reading = widget.reading;
    if (reading == null) return const SliverToBoxAdapter();
    if (reading.balanceOnly) {
      return const SliverToBoxAdapter(
        child: Padding(
          padding: EdgeInsets.all(24),
          child: Text('Activity is unavailable for this account type.'),
        ),
      );
    }
    final format = DateFormat.yMMMM();
    String period(Transaction row) =>
        row.day == null ? 'Undated' : format.format(row.day!);
    final months = reading.transactions.map(period).toSet();
    final periodRows = month == null
        ? reading.transactions
        : reading.transactions.where((row) => period(row) == month).toList();
    final rows = search == null
        ? periodRows
        : periodRows
              .where(
                (row) =>
                    [
                      row.label,
                      row.originalLabel,
                      row.simplifiedLabel,
                      row.category,
                      row.kind,
                      if (row.pending == true) 'Pending',
                    ].whereType<String>().any(
                      (v) => v.toLowerCase().contains(search!),
                    ),
              )
              .toList();
    final now = DateTime.now();
    return SliverMainAxisGroup(
      slivers: [
        SliverToBoxAdapter(
          child: Padding(
            padding: const EdgeInsets.fromLTRB(22, 6, 22, 0),
            child: Row(
              children: [
                Expanded(
                  child: search == null
                      ? Text("Activity", style: text.headlineSmall)
                      : TextField(
                          autofocus: true,
                          autocorrect: false,
                          enableSuggestions: false,
                          enableIMEPersonalizedLearning: false,
                          decoration: const InputDecoration(
                            hintText: 'Search activity',
                          ),
                          onChanged: (v) =>
                              setState(() => search = v.trim().toLowerCase()),
                        ),
                ),
                IconButton(
                  tooltip: search == null ? 'Search activity' : 'Close search',
                  onPressed: () =>
                      setState(() => search = search == null ? '' : null),
                  icon: Icon(
                    search == null ? Icons.search_rounded : Icons.close_rounded,
                  ),
                ),
              ],
            ),
          ),
        ),
        if (months.length > 1)
          SliverToBoxAdapter(
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 24),
              child: DropdownButton<String>(
                value: month ?? '',
                isExpanded: true,
                onChanged: (value) =>
                    setState(() => month = value == '' ? null : value),
                items: [
                  const DropdownMenuItem(value: '', child: Text('All months')),
                  for (final value in months)
                    DropdownMenuItem(value: value, child: Text(value)),
                ],
              ),
            ),
          ),
        SliverToBoxAdapter(
          child: Padding(
            padding: const EdgeInsets.fromLTRB(24, 8, 24, 0),
            child: Text(
              [
                if (reading.cardsAndAtmsOnly)
                  'Card payments and cash withdrawals only.',
                if (rows.isEmpty && search != null)
                  'No matching payments.'
                else if (rows.isEmpty)
                  'The bank returned no payments for this account.'
                else if (month != null)
                  'Showing ${rows.length} of ${reading.transactions.length} entries.'
                else if (!reading.cardsAndAtmsOnly)
                  'Older payments may exist.',
              ].join(' '),
              style: text.bodyMedium?.copyWith(color: quiet),
            ),
          ),
        ),
        SliverList.builder(
          itemCount: rows.length,
          itemBuilder: (context, index) {
            final row = rows[index];
            final entry = _Row(
              row: row,
              reading: reading,
              account: widget.account,
            );
            if (index > 0 && rows[index - 1].day == row.day) return entry;
            return Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Padding(
                  padding: const EdgeInsets.fromLTRB(24, 16, 24, 4),
                  child: Semantics(
                    header: true,
                    child: Text(
                      dayName(row.day, now),
                      style: text.titleMedium?.copyWith(color: quiet),
                    ),
                  ),
                ),
                entry,
              ],
            );
          },
        ),
      ],
    );
  }
}

class _Row extends StatelessWidget {
  const _Row({required this.row, required this.reading, required this.account});
  final Account account;

  final Transaction row;
  final Reading reading;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return Material(
      type: MaterialType.transparency,
      child: InkWell(
        onTap: () => showModalBottomSheet<void>(
          context: context,
          isScrollControlled: true,
          builder: (context) =>
              _Details(row: row, reading: reading, account: account),
        ),
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 12),
          child: Row(
            children: [
              if (MediaQuery.textScalerOf(context).scale(16) <= 21) ...[
                CircleAvatar(
                  radius: 18,
                  backgroundColor: Theme.of(
                    context,
                  ).colorScheme.surfaceContainer,
                  child: Icon(
                    row.amountMinor > 0
                        ? Icons.south_west_rounded
                        : Icons.north_east_rounded,
                    size: 18,
                    color: row.amountMinor > 0
                        ? Hoard.of(context).credit
                        : Hoard.of(context).quiet,
                  ),
                ),
                const SizedBox(width: 12),
              ],
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(row.label, style: text.bodyLarge),
                    if (row.cardWarning != null)
                      Text(
                        'Fortuneo notice',
                        style: text.labelMedium?.copyWith(
                          color: Theme.of(context).colorScheme.primary,
                        ),
                      ),
                    if (row.pending == true || row.category != null)
                      Text(
                        [
                          if (row.pending == true) 'Pending',
                          ?row.category,
                        ].join(' · '),
                        style: text.bodySmall?.copyWith(
                          color: row.pending == true
                              ? Theme.of(context).colorScheme.primary
                              : Hoard.of(context).quiet,
                        ),
                      ),
                  ],
                ),
              ),
              const SizedBox(width: 16),
              Expanded(
                child: FittedBox(
                  alignment: Alignment.centerRight,
                  fit: BoxFit.scaleDown,
                  child: _Amount(
                    row: row,
                    reading: reading,
                    style: text.titleMedium,
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _Amount extends StatelessWidget {
  const _Amount({
    required this.row,
    required this.reading,
    required this.style,
  });

  final Transaction row;
  final Reading reading;
  final TextStyle? style;

  @override
  Widget build(BuildContext context) => Text(
    money(row.amountMinor, reading.currency, reading.minorDigits, sign: true),
    style: row.amountMinor > 0
        ? style?.copyWith(color: Hoard.of(context).credit)
        : style,
  );
}

class _Details extends StatelessWidget {
  const _Details({
    required this.row,
    required this.reading,
    required this.account,
  });
  final Account account;

  final Transaction row;
  final Reading reading;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final now = DateTime.now();
    return SafeArea(
      child: SingleChildScrollView(
        padding: const EdgeInsets.fromLTRB(24, 0, 24, 24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(row.label, style: text.titleLarge),
            const SizedBox(height: 4),
            _Amount(
              row: row,
              reading: reading,
              style: text.displayLarge?.copyWith(
                fontSize: 40,
                letterSpacing: -1,
                color: Theme.of(context).colorScheme.onSurface,
              ),
            ),
            const SizedBox(height: 16),
            if (row.pending == true)
              Text(
                'Pending',
                style: text.titleMedium?.copyWith(
                  color: Theme.of(context).colorScheme.primary,
                ),
              ),
            if (row.cardWarning case (final title, final message))
              Container(
                margin: const EdgeInsets.symmetric(vertical: 10),
                padding: const EdgeInsets.all(14),
                decoration: BoxDecoration(
                  color: Theme.of(context).colorScheme.surfaceContainer,
                  borderRadius: BorderRadius.circular(14),
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        const Icon(Icons.info_outline, size: 20),
                        const SizedBox(width: 8),
                        Expanded(child: Text(title, style: text.titleMedium)),
                      ],
                    ),
                    const SizedBox(height: 6),
                    Text(message, style: text.bodyMedium),
                  ],
                ),
              ),
            if (row.category case final category?)
              Text(category, style: text.titleMedium),
            if (row.kind case final kind?) Text(kind, style: text.bodyMedium),
            for (final (name, value) in [
              ('Original reference', row.originalLabel),
              ('Simplified label', row.simplifiedLabel),
            ])
              if (value != null) ...[
                const SizedBox(height: 12),
                Text(
                  name,
                  style: text.labelMedium?.copyWith(
                    color: Hoard.of(context).quiet,
                  ),
                ),
                Text(value, style: text.bodyLarge),
              ],
            if (account.bank case final FortuneoReader bank
                when row.hasDetails &&
                    bank.lastReadAt == reading.receivedAt &&
                    !account.needsSignIn)
              _BankDetails(account, bank, reading, row),
            for (final (name, day) in [
              (row.pending == true ? 'Transaction date' : 'Paid', row.paid),
              ('Booked by the bank', row.booked),
              ('Accounting date', row.accounted),
              ('Value date', row.valued),
            ])
              if (day != null)
                Padding(
                  padding: const EdgeInsets.symmetric(vertical: 6),
                  child: Wrap(
                    alignment: WrapAlignment.spaceBetween,
                    spacing: 16,
                    children: [
                      Text(
                        name,
                        style: text.bodyMedium?.copyWith(
                          color: Hoard.of(context).quiet,
                        ),
                      ),
                      Text(dayName(day, now), style: text.bodyMedium),
                    ],
                  ),
                ),
          ],
        ),
      ),
    );
  }
}

class _BankDetails extends StatefulWidget {
  const _BankDetails(this.account, this.bank, this.reading, this.row);
  final Account account;
  final FortuneoReader bank;
  final Reading reading;
  final Transaction row;

  @override
  State<_BankDetails> createState() => _BankDetailsState();
}

class _BankDetailsState extends State<_BankDetails>
    with WidgetsBindingObserver {
  int? receiptReview;
  int lifecycle = 0;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state != AppLifecycleState.resumed) lifecycle++;
  }

  bool active(int epoch) =>
      mounted &&
      lifecycle == epoch &&
      WidgetsBinding.instance.lifecycleState == AppLifecycleState.resumed &&
      ModalRoute.of(context)?.isCurrent == true &&
      widget.account.displayed == widget.reading &&
      widget.bank.lastReadAt == widget.reading.receivedAt &&
      !widget.account.needsSignIn;

  Future<void> receipt(int review) async {
    final epoch = lifecycle;
    if (loading || !active(epoch)) return;
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Request transfer receipt?'),
        scrollable: true,
        content: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(widget.row.label),
            _Amount(
              row: widget.row,
              reading: widget.reading,
              style: Theme.of(ctx).textTheme.titleLarge,
            ),
            const SizedBox(height: 12),
            const Text(
              'Fortuneo will generate a PDF. Choose a private location. The saved copy stays outside the app lock.',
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
            child: const Text('Request PDF'),
          ),
        ],
      ),
    );
    if (confirmed != true || !active(epoch) || review != receiptReview) return;
    setState(() {
      receiptReview = null;
      error = null;
      loading = true;
    });
    try {
      final result = await widget.account.service(() async {
        var reply = await widget.bank.action({
          'op': 'generate_receipt',
          'review': review,
        });
        for (var attempt = 0; attempt < 10; attempt++) {
          if (attempt > 0) {
            await Future<void>.delayed(const Duration(milliseconds: 1500));
          }
          if (!active(epoch)) return null;
          reply = await widget.bank.action({
            'op': 'check_receipt',
            'ticket': reply['ticket']! as int,
          });
          if (reply['archive'] case final String pdf) return pdf;
        }
        return null;
      });
      if (result == null || !active(epoch)) {
        error = 'Receipt interrupted. Reopen the payment details.';
        return;
      }
      final bytes = base64Decode(result);
      try {
        await const MethodChannel(
          'hoardling/export',
        ).invokeMethod<void>('receipt', bytes);
      } finally {
        bytes.fillRange(0, bytes.length, 0);
      }
    } catch (e) {
      error = e is Problem
          ? e.message
          : 'Could not save this receipt. Reopen the payment details.';
    } finally {
      if (mounted) setState(() => loading = false);
    }
  }

  bool loading = false;
  List<String>? info;
  String? error;

  Future<void> load() async {
    final account = widget.account;
    final reading = widget.reading;
    if (loading) return;
    if (account.displayed != reading ||
        widget.bank.lastReadAt != reading.receivedAt) {
      setState(() => error = 'Open the latest activity to check this payment.');
      return;
    }
    setState(() {
      loading = true;
      error = null;
    });
    try {
      final response = await account.service(
        () => widget.bank.action({
          'op': 'transaction_details',
          'account': account.selected,
          'index': reading.transactions.indexOf(widget.row),
          'received_at_ms': reading.receivedAt.millisecondsSinceEpoch,
        }),
      );
      if (!mounted || account.displayed != reading) return;
      info = (response['info']! as List).cast<String>();
      receiptReview = response['receiptReview'] as int?;
    } catch (e) {
      error = e is Problem ? e.message : 'Could not load payment details.';
    } finally {
      if (mounted) setState(() => loading = false);
    }
  }

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.symmetric(vertical: 12),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        if (info case final details?) ...[
          const Divider(),
          for (final line in details)
            Padding(
              padding: const EdgeInsets.symmetric(vertical: 5),
              child: Text(line),
            ),
          if (receiptReview case final review?)
            OutlinedButton.icon(
              onPressed: () => receipt(review),
              icon: const Icon(Icons.picture_as_pdf_outlined),
              label: const Text('Download transfer receipt'),
            ),
          if (loading) const Text('Preparing receipt…'),
          const Divider(),
        ],
        if (error case final notice?)
          Text(
            notice,
            style: TextStyle(color: Theme.of(context).colorScheme.error),
          ),
        if (loading)
          const LinearProgressIndicator()
        else if (info == null) ...[
          OutlinedButton.icon(
            onPressed: load,
            icon: const Icon(Icons.receipt_long_outlined),
            label: const Text('Get payment details'),
          ),
        ],
      ],
    ),
  );
}
