import 'package:flutter/material.dart';

import 'account.dart';
import 'dragon.dart';
import 'format.dart';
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
                sliver: _History(account.reading),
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
    final reading = account.reading;
    final problem = account.problem;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(24, 20, 24, 0),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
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
                  reading.cardsAndAtmsOnly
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

class _History extends StatelessWidget {
  const _History(this.reading);

  final Reading? reading;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final quiet = Hoard.of(context).quiet;
    final reading = this.reading;
    if (reading == null) return const SliverToBoxAdapter();
    final rows = reading.transactions;
    final now = DateTime.now();
    return SliverList.builder(
      itemCount: rows.length + 1,
      itemBuilder: (context, index) {
        if (index == rows.length) {
          return Padding(
            padding: const EdgeInsets.fromLTRB(24, 24, 24, 0),
            child: Text(
              rows.isEmpty
                  ? 'The bank returned no payments for this account.'
                  : reading.cardsAndAtmsOnly
                  ? 'Card payments and cash withdrawals only. '
                        'The bank left out everything else.'
                  : 'That is everything the bank returned. '
                        'Older payments may exist.',
              style: text.bodyMedium?.copyWith(color: quiet),
            ),
          );
        }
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
