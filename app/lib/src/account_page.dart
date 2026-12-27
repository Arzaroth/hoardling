import 'package:flutter/material.dart';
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
            DecoratedSliver(
              decoration: BoxDecoration(
                color: sheet,
                borderRadius: const BorderRadius.vertical(
                  top: Radius.circular(28),
                ),
              ),
              sliver: SliverPadding(
                padding: const EdgeInsets.only(top: 12),
                sliver: _History(account.displayed),
              ),
            ),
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

class _Header extends StatelessWidget {
  const _Header(this.account);

  final Account account;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final reading = account.displayed;
    final problem = account.problem;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(24, 20, 24, 0),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              if (account.personal && reading != null) _Accounts(account),
              if (!account.personal || reading != null)
                SizedBox(
                  height: MediaQuery.textScalerOf(context).scale(60),
                  child: reading == null
                      ? null
                      : FittedBox(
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
              if (account.personal && reading != null)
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
              if (account.bank?.signedInAt case final signedIn?)
                Text(
                  "Signed in ${readAt(signedIn, DateTime.now())}${account.bank!.usedSms ? ' · SMS' : ''}",
                  style: text.bodyMedium?.copyWith(
                    color: Hoard.of(context).mist,
                  ),
                ),
              Wrap(
                spacing: 18,
                children: [
                  TextButton(
                    onPressed: account.busy
                        ? null
                        : account.needsSignIn
                        ? account.connect
                        : account.refresh,
                    style: TextButton.styleFrom(
                      padding: EdgeInsets.zero,
                      foregroundColor: Hoard.butter,
                      disabledForegroundColor: Hoard.of(context).mist,
                      textStyle: text.labelLarge,
                    ),
                    child: Text(
                      account.busy
                          ? 'Refreshing'
                          : account.needsSignIn
                          ? account.personal
                                ? 'Sign in to ${account.choice.name}'
                                : 'Sign in again'
                          : 'Refresh',
                    ),
                  ),
                  if (account.bank?.signedInAt != null)
                    TextButton(
                      onPressed: account.busy ? null : account.signOut,
                      style: TextButton.styleFrom(
                        foregroundColor: Hoard.butter,
                      ),
                      child: const Text('Sign out'),
                    ),
                  if (account.bank case final FortuneoReader bank
                      when bank.signedInAt != null &&
                          bank.choice.id == 'fortuneo')
                    TextButton.icon(
                      onPressed: account.busy
                          ? null
                          : () => Navigator.push<void>(
                              context,
                              MaterialPageRoute(
                                builder: (_) => FortuneoServices(account, bank),
                              ),
                            ),
                      style: TextButton.styleFrom(foregroundColor: Hoard.gold),
                      icon: const Icon(Icons.swap_horiz),
                      label: const Text('Transfers & cards'),
                    ),
                ],
              ),
            ],
          ),
        ),
        Align(
          alignment: Alignment.bottomRight,
          child: Padding(
            padding: const EdgeInsets.only(right: 20),
            child: Dragon(busy: account.busy),
          ),
        ),
      ],
    );
  }

  String _status(Reading? reading, Problem? problem) {
    if (reading == null) {
      return problem?.message ??
          (account.personal && !account.busy
              ? 'Read your current balance and recent activity. ${account.choice.name} may ask for a sign-in SMS.'
              : 'Reading your account');
    }
    final time = readAt(reading.receivedAt, DateTime.now());
    if (account.personal &&
        account.restored &&
        account.bank?.lastReadAt != reading.receivedAt) {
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
  const _History(this.reading);
  final Reading? reading;

  @override
  State<_History> createState() => _HistoryState();
}

class _HistoryState extends State<_History> {
  String? month;

  @override
  void didUpdateWidget(_History oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.reading != widget.reading) month = null;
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
    final rows = month == null
        ? reading.transactions
        : reading.transactions.where((row) => period(row) == month).toList();
    final now = DateTime.now();
    return SliverMainAxisGroup(
      slivers: [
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
                if (rows.isEmpty)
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
            final entry = _Row(row: row, reading: reading);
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
                      style: text.bodyMedium?.copyWith(color: quiet),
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
  const _Row({required this.row, required this.reading});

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
          builder: (context) => _Details(row: row, reading: reading),
        ),
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 12),
          child: Row(
            children: [
              Expanded(child: Text(row.label, style: text.bodyLarge)),
              const SizedBox(width: 16),
              _Amount(row: row, reading: reading, style: text.titleMedium),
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
  const _Details({required this.row, required this.reading});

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
            for (final (name, day) in [
              ('Paid', row.paid),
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
