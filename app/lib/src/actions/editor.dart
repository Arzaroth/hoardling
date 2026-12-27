import 'package:flutter/material.dart';

import 'demo_bank.dart';

typedef Fields = List<Widget> Function(StateSetter update);

class Editor {
  const Editor(this.title, this.fields, this.prepare);
  final String title;
  final Fields fields;
  final Review Function() prepare;
}

class EditorPage extends StatefulWidget {
  const EditorPage(this.editor, this.confirm, {super.key});
  final Editor editor;
  final Future<bool> Function(Review) confirm;

  @override
  State<EditorPage> createState() => _EditorState();
}

class _EditorState extends State<EditorPage> {
  String? error;

  @override
  Widget build(BuildContext context) => Scaffold(
    backgroundColor: Theme.of(context).colorScheme.surface,
    appBar: AppBar(title: Text(widget.editor.title)),
    body: SafeArea(
      child: SingleChildScrollView(
        padding: const EdgeInsets.all(20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            const Text('Demo only · Use fictional data'),
            for (final field in widget.editor.fields(setState))
              Padding(padding: const EdgeInsets.only(top: 16), child: field),
            if (error != null)
              Text(
                error!,
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            const SizedBox(height: 24),
            FilledButton(
              onPressed: () async {
                try {
                  final review = widget.editor.prepare();
                  setState(() => error = null);
                  final done = await widget.confirm(review);
                  if (done && context.mounted) Navigator.pop(context);
                } on String catch (message) {
                  setState(() => error = message);
                }
              },
              child: const Text('Review'),
            ),
          ],
        ),
      ),
    ),
  );
}

Widget _choose<T extends Object>(
  String label,
  T? value,
  Iterable<T> items,
  String Function(T) describe,
  ValueChanged<T> select,
) => DropdownButtonFormField<T>(
  initialValue: value,
  isExpanded: true,
  decoration: InputDecoration(
    labelText: label,
    border: const OutlineInputBorder(),
  ),
  items: [
    for (final item in items)
      DropdownMenuItem(value: item, child: Text(describe(item))),
  ],
  onChanged: (item) => select(item!),
);

Widget _amount(
  String initial,
  ValueChanged<String> change, {
  String label = 'Amount',
}) => TextFormField(
  initialValue: initial,
  onChanged: change,
  keyboardType: const TextInputType.numberWithOptions(decimal: true),
  decoration: InputDecoration(
    labelText: label,
    suffixText: 'EUR',
    border: const OutlineInputBorder(),
  ),
);

Widget _calendar(
  String title,
  DateTime first,
  DateTime? day,
  ValueChanged<DateTime> select,
) => Builder(
  builder: (context) => OutlinedButton.icon(
    icon: const Icon(Icons.calendar_today_outlined),
    label: Text(day == null ? title : '$title · ${date(day)}'),
    onPressed: () async {
      final picked = await showDatePicker(
        context: context,
        initialDate: day ?? first,
        firstDate: first,
        lastDate: DateTime(first.year + 10, 12, 31),
      );
      if (picked != null && context.mounted) {
        select(DateTime.utc(picked.year, picked.month, picked.day));
      }
    },
  ),
);

Editor payment(DemoBank bank, {int? edit, bool future = false}) {
  final old = bank.orders[edit];
  var from = old?.from ?? bank.accounts.keys.first;
  Person? to = old?.to;
  var value = old == null ? '' : (old.cents / 100).toStringAsFixed(2);
  var reference = old?.reference ?? '';
  var frequency = old?.frequency ?? (future ? Frequency.once : Frequency.now);
  final tomorrow = bank.day.add(const Duration(days: 1));
  var start = old?.due ?? tomorrow;
  var end = old?.end;
  return Editor(
    edit == null ? 'New transfer' : 'Edit transfer',
    (update) => [
      _choose(
        'Debit account',
        from,
        bank.accounts.keys,
        (k) => '$k · ${euros(bank.accounts[k]!)}',
        (v) => from = v,
      ),
      _choose(
        'Beneficiary',
        to,
        bank.people.keys.where(bank.eligible),
        (p) => p.name,
        (v) => to = v,
      ),
      _amount(value, (v) => value = v),
      TextFormField(
        initialValue: reference,
        maxLength: 70,
        onChanged: (v) => reference = v,
        decoration: const InputDecoration(
          labelText: 'Reference (optional)',
          border: OutlineInputBorder(),
        ),
      ),
      _choose(
        'When',
        frequency,
        Frequency.values.where((f) => edit == null || f.scheduled),
        (f) => f.label,
        (v) => update(() => frequency = v),
      ),
      if (frequency.scheduled)
        _calendar(
          'First date',
          tomorrow,
          start,
          (v) => update(() {
            start = v;
            if (end?.isBefore(v) ?? false) end = null;
          }),
        ),
      if (frequency.repeats) ...[
        _calendar(
          'End date (optional)',
          start,
          end,
          (v) => update(() => end = v),
        ),
        if (end != null)
          TextButton(
            onPressed: () => update(() => end = null),
            child: const Text('No end date'),
          ),
      ],
    ],
    () {
      if (to == null) throw 'Select an active beneficiary.';
      final unchanged =
          old != null && start == old.due && frequency == old.frequency;
      return bank.transfer(
        Transfer(
          from,
          to!,
          amount(value),
          reference.trim(),
          frequency,
          unchanged
              ? old.start
              : frequency.scheduled
              ? start
              : bank.day,
          occurrence: unchanged ? old.occurrence : 0,
          end: frequency.repeats ? end : null,
        ),
        edit: edit,
      );
    },
  );
}

Editor recipient(DemoBank bank, [Person? old]) {
  final available = DemoBank.directory.where(
    (p) => !bank.people.containsKey(p),
  );
  Person? person;
  return Editor(
    old == null ? 'Add beneficiary' : 'Edit beneficiary',
    (update) => [
      if (old != null) Text('Replacing ${old.name}\n${old.iban}'),
      const Text(
        'Select a verified name and IBAN from the demo directory. New details activate the next demo day.',
      ),
      for (final p in available)
        ListTile(
          title: Text(p.name),
          subtitle: Text(p.iban),
          selected: person == p,
          leading: Icon(
            person == p
                ? Icons.radio_button_checked
                : Icons.radio_button_unchecked,
          ),
          onTap: () => update(() => person = p),
        ),
    ],
    () {
      if (person == null) throw 'Choose a beneficiary.';
      return bank.beneficiary(old, person);
    },
  );
}

Editor settings(DemoBank bank, String id) {
  final card = bank.cards[id]!;
  var locked = card.locked;
  var online = card.online;
  var limit = (card.limit / 100).toStringAsFixed(2);
  return Editor(
    'Card settings',
    (update) => [
      Text('${card.account} · $id'),
      SwitchListTile(
        title: const Text('Temporary lock'),
        value: locked,
        onChanged: (v) => update(() => locked = v),
      ),
      SwitchListTile(
        title: const Text('Online payments'),
        value: online,
        onChanged: (v) => update(() => online = v),
      ),
      _amount(limit, (v) => limit = v, label: 'Payment limit'),
    ],
    () =>
        bank.settings(id, locked: locked, online: online, limit: amount(limit)),
  );
}

Editor issuance(DemoBank bank, String id) {
  var value = '';
  var days = 7;
  return Editor(
    'New virtual card',
    (update) => [
      Text('Single use · $id\nUp to ${euros(bank.cards[id]!.limit)}'),
      _amount(value, (v) => value = v),
      _choose(
        'Valid for',
        days,
        [1, 7, 14, 30],
        (n) => n == 1 ? '1 day' : '$n days',
        (v) => days = v,
      ),
    ],
    () => bank.issue(id, amount(value), days),
  );
}
