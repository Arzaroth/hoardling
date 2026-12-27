import 'package:flutter/material.dart';

import '../theme.dart';
import 'demo_bank.dart';
import 'editor.dart';

void openDemoBank(BuildContext context) => Navigator.push(
  context,
  MaterialPageRoute<void>(builder: (_) => const BankingDemo()),
);

class BankingDemo extends StatefulWidget {
  const BankingDemo({super.key});
  @override
  State<BankingDemo> createState() => _BankingDemoState();
}

class _BankingDemoState extends State<BankingDemo> with WidgetsBindingObserver {
  final bank = DemoBank();
  int tab = 0;
  int? revealed;
  String? notice;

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
    if (state == AppLifecycleState.resumed) return;
    bank.abandon();
    if (revealed != null) setState(() => revealed = null);
  }

  void edit(Editor editor) {
    Navigator.push<void>(
      context,
      MaterialPageRoute(builder: (_) => EditorPage(editor, approve)),
    );
  }

  void result(Receipt? receipt) => setState(() {
    revealed = null;
    notice = receipt == null ? null : '${receipt.status} · ${receipt.title}';
  });

  Future<void> confirm(Review Function() prepare) async {
    try {
      await approve(prepare());
    } on String catch (message) {
      setState(() => notice = message);
    }
  }

  Future<bool> approve(Review review) async {
    var response = Response.success;
    final approved = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        scrollable: true,
        title: Text(review.title),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(review.details),
            const SizedBox(height: 16),
            const Text('Simulation only. Nothing will be sent to Fortuneo.'),
            const SizedBox(height: 12),
            DropdownButtonFormField<Response>(
              initialValue: response,
              isExpanded: true,
              decoration: const InputDecoration(labelText: 'Demo response'),
              items: const [
                DropdownMenuItem(
                  value: Response.success,
                  child: Text('Accept'),
                ),
                DropdownMenuItem(
                  value: Response.refused,
                  child: Text('Decline'),
                ),
                DropdownMenuItem(
                  value: Response.lost,
                  child: Text('Lose reply'),
                ),
              ],
              onChanged: (v) => response = v!,
            ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context, false),
            child: const Text('Back'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(context, true),
            child: const Text('Approve demo'),
          ),
        ],
      ),
    );
    if (!mounted) return false;
    if (approved == true) {
      result(bank.approve(review, response));
      return true;
    } else {
      bank.abandon();
      return false;
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Scaffold(
      backgroundColor: theme.colorScheme.surface,
      appBar: AppBar(title: const Text('Banking demo')),
      body: SafeArea(
        child: Column(
          children: [
            Container(
              color: Hoard.of(context).lagoon,
              padding: const EdgeInsets.fromLTRB(20, 12, 20, 6),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  const Text(
                    'Fictional data · Resets on exit',
                    style: TextStyle(color: Hoard.butter),
                  ),
                  Row(
                    children: [
                      Expanded(
                        child: Text(
                          date(bank.day),
                          style: theme.textTheme.titleLarge?.copyWith(
                            color: Hoard.butter,
                          ),
                        ),
                      ),
                      TextButton.icon(
                        icon: const Icon(Icons.fast_forward_rounded),
                        label: const Text('Next day'),
                        style: TextButton.styleFrom(
                          foregroundColor: Hoard.gold,
                        ),
                        onPressed: bank.uncertain
                            ? null
                            : () => setState(() {
                                bank.nextDay();
                                revealed = null;
                                notice = null;
                              }),
                      ),
                    ],
                  ),
                ],
              ),
            ),
            if (bank.uncertain)
              Expanded(
                child: Center(
                  child: Padding(
                    padding: const EdgeInsets.all(24),
                    child: Column(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        const Text(
                          'No reply received. Check the original request before trying another action.',
                        ),
                        FilledButton(
                          onPressed: () => result(bank.checkStatus()),
                          child: const Text('Check status'),
                        ),
                      ],
                    ),
                  ),
                ),
              )
            else ...[
              if (notice != null)
                ListTile(
                  tileColor: theme.colorScheme.secondaryContainer,
                  title: Text(notice!),
                  trailing: IconButton(
                    tooltip: 'Dismiss',
                    icon: const Icon(Icons.close),
                    onPressed: () => setState(() => notice = null),
                  ),
                ),
              Expanded(
                child: ListView(
                  key: ValueKey(tab),
                  padding: const EdgeInsets.all(16),
                  children: switch (tab) {
                    0 => transfers(),
                    1 => upcoming(),
                    2 => people(),
                    _ => cards(),
                  },
                ),
              ),
            ],
          ],
        ),
      ),
      bottomNavigationBar: NavigationBar(
        selectedIndex: tab,
        onDestinationSelected: (index) => setState(() {
          tab = index;
          notice = null;
          revealed = null;
        }),
        destinations: const [
          NavigationDestination(
            icon: Icon(Icons.swap_horiz),
            label: 'Transfers',
          ),
          NavigationDestination(
            icon: Icon(Icons.event_repeat),
            label: 'Scheduled',
          ),
          NavigationDestination(
            icon: Icon(Icons.people_outline),
            label: 'People',
          ),
          NavigationDestination(icon: Icon(Icons.credit_card), label: 'Cards'),
        ],
      ),
    );
  }

  Widget heading(String title) => Padding(
    padding: const EdgeInsets.symmetric(vertical: 12),
    child: Text(title, style: Theme.of(context).textTheme.titleLarge),
  );

  Widget action(String label, VoidCallback run) =>
      FilledButton(onPressed: run, child: Text(label));

  Widget panel(String title, String details, List<Widget> buttons) => Card(
    child: Padding(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(title, style: Theme.of(context).textTheme.titleMedium),
          const SizedBox(height: 6),
          Text(details),
          const SizedBox(height: 8),
          Wrap(spacing: 8, runSpacing: 4, children: buttons),
        ],
      ),
    ),
  );

  List<Widget> transfers() => [
    for (final account in bank.accounts.entries)
      ListTile(
        title: Text(account.key),
        trailing: Text(
          euros(account.value),
          style: Theme.of(context).textTheme.titleLarge,
        ),
      ),
    newPayment(false),
    heading('Activity'),
    if (bank.activity.isEmpty)
      const Text('Your demo confirmations will appear here.'),
    for (final r in bank.activity)
      ListTile(
        title: Text(r.title),
        subtitle: Text('${r.status} · ${date(r.day)} · #${r.id}'),
      ),
  ];

  Widget newPayment(bool future) => bank.people.keys.any(bank.eligible)
      ? action(
          future ? 'Schedule transfer' : 'New transfer',
          () => edit(payment(bank, future: future)),
        )
      : const Text(
          'Add a beneficiary in People and advance to the activation date.',
        );

  List<Widget> upcoming() => [
    newPayment(true),
    heading('Upcoming transfers'),
    if (bank.orders.isEmpty) const Text('No scheduled transfers.'),
    for (final MapEntry(key: id, value: t) in bank.orders.entries)
      panel('${t.frequency.label} · ${euros(t.cents)}', bank.describe(t), [
        if (t.due.isAfter(bank.day)) ...[
          action('Edit', () => edit(payment(bank, edit: id))),
          if (t.next != null)
            TextButton(
              onPressed: () => confirm(() => bank.cancel(id, skip: true)),
              child: const Text('Skip next'),
            ),
          TextButton(
            onPressed: () => confirm(() => bank.cancel(id)),
            child: Text(
              t.frequency.repeats ? 'Cancel series' : 'Cancel transfer',
            ),
          ),
        ] else
          const Text('Processing'),
      ]),
  ];

  List<Widget> people() => [
    if (bank.people.length < DemoBank.directory.length)
      action('Add beneficiary', () => edit(recipient(bank))),
    heading('Beneficiaries'),
    for (final MapEntry(key: p, value: day) in bank.people.entries)
      panel(
        p.name,
        '${p.iban}\n${bank.eligible(p) ? "Active" : "Active on ${date(day)}"}',
        [
          if (bank.people.length < DemoBank.directory.length)
            action('Edit', () => edit(recipient(bank, p))),
          TextButton(
            onPressed: () => confirm(() => bank.beneficiary(p, null)),
            child: const Text('Remove'),
          ),
        ],
      ),
  ];

  List<Widget> cards() => [
    for (final MapEntry(key: id, value: card) in bank.cards.entries)
      panel(
        '${card.account}   $id',
        '${card.locked ? "Locked" : "Unlocked"} · Online ${card.online ? "on" : "off"}\nPayment limit ${euros(card.limit)}',
        [
          action('Settings', () => edit(settings(bank, id))),
          if (bank.canIssue(id))
            TextButton(
              onPressed: () => edit(issuance(bank, id)),
              child: const Text('New virtual card'),
            ),
        ],
      ),
    heading('Fortuneo virtual cards'),
    if (bank.virtual.isEmpty)
      const Text(
        'Choose an eligible unlocked card with online payments enabled.',
      ),
    for (final MapEntry(key: id, value: card) in bank.virtual.entries)
      panel(
        'Virtual #$id · ${euros(card.limit)}',
        '${card.source} · ${bank.active(id) ? "Expires" : "Expired"} ${date(card.expiry)}'
            '${revealed == id ? "\nDEMO-ONLY-$id · Code XXX" : ""}',
        [
          if (bank.active(id)) ...[
            action(
              revealed == id ? 'Hide' : 'Reveal',
              () => setState(() => revealed = revealed == id ? null : id),
            ),
            TextButton(
              onPressed: () => confirm(() => bank.revoke(id)),
              child: const Text('Revoke'),
            ),
          ],
        ],
      ),
  ];
}
