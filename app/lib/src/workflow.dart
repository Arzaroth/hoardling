import 'dart:convert';

import 'package:flutter/material.dart';

import 'account.dart';
import 'engine.dart';
import 'services.dart';
import 'model.dart';

enum BankTask {
  inbox('Inbox', Icons.mail_outline_rounded),
  contact('Write to Fortuneo', Icons.edit_note_rounded),
  thresholds('Alert thresholds', Icons.notifications_active_outlined),
  region('Geographic protection', Icons.public_rounded, true),
  contactless('Contactless status', Icons.contactless_outlined, true),
  online('Internet payments', Icons.shield_outlined, true),
  limits('Card limits', Icons.speed_rounded, true),
  orders('Scheduled transfers', Icons.event_repeat_rounded, true),
  external('External accounts', Icons.account_balance_outlined, true),
  mandates('Direct debit mandates', Icons.receipt_long_outlined, true),
  documents('Statements', Icons.description_outlined, true);

  const BankTask(this.title, this.icon, [this.current = false]);
  final String title;
  final IconData icon;
  final bool current;
}

void openTask(
  BuildContext context,
  Account account,
  FortuneoReader reader,
  BankTask task,
) {
  Navigator.push<void>(
    context,
    MaterialPageRoute(builder: (_) => WorkflowPage(account, reader, task)),
  );
}

class WorkflowPage extends StatefulWidget {
  const WorkflowPage(this.account, this.reader, this.task, {super.key});
  final Account account;
  final FortuneoReader reader;
  final BankTask task;
  @override
  State<WorkflowPage> createState() => _WorkflowState();
}

class _WorkflowState extends State<WorkflowPage> {
  List<Json> rows = [];
  int version = 0;
  bool busy = false;
  String? error;
  String? result;
  Json? message;

  bool get current =>
      widget.account.displayed?.product == 'current' &&
      widget.reader.lastReadAt == widget.account.reading?.receivedAt;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted &&
          !widget.account.needsSignIn &&
          (!widget.task.current || current)) {
        load();
      }
    });
  }

  Future<Json?> run(Json request) async {
    if (busy) return null;
    setState(() {
      busy = true;
      error = null;
    });
    try {
      final reply = await widget.account.service(
        () => widget.reader.action(request),
      );
      return mounted ? reply : null;
    } catch (e) {
      if (mounted) {
        setState(
          () => error = e is Problem
              ? e.message
              : 'Could not read the bank response.',
        );
      }
      return null;
    } finally {
      if (mounted) setState(() => busy = false);
    }
  }

  Future<void> load() async {
    setState(() {
      rows = [];
      message = null;
      result = null;
    });
    final response = await run({
      'op': 'open',
      'page': widget.task.name,
      'account': widget.account.selected,
    });
    if (response == null) return;
    setState(() {
      version = response['version']! as int;
      rows = (response['rows']! as List).cast<Json>();
    });
  }

  Future<void> select(int index) async {
    final row = rows[index];
    if (row['edit'] == 'read') {
      final reply = await run({
        'op': 'select',
        'version': version,
        'index': index,
      });
      if (mounted && reply != null) setState(() => message = reply);
      return;
    }
    final input = await showModalBottomSheet<String>(
      context: context,
      useSafeArea: true,
      isScrollControlled: true,
      builder: (_) => _Editor(row),
    );
    if (!mounted || input == null) return;
    final preview = await run({
      'op': 'review',
      'version': version,
      'index': index,
      'input': input,
    });
    if (!mounted || preview == null) return;
    final accepted = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        scrollable: true,
        title: Text(
          row['edit'] == 'message' ? 'Review message' : 'Review change',
        ),
        content: Text(preview['summary']! as String),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx, false),
            child: const Text('Cancel'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(ctx, true),
            child: Text(
              row['edit'] == 'message' ? 'Send message' : 'Confirm change',
            ),
          ),
        ],
      ),
    );
    if (!mounted) return;
    if (accepted != true) {
      await load();
      return;
    }
    setState(() => rows = []);
    final response = await run({
      'op': 'confirm',
      'version': preview['version'],
    });
    if (mounted && response != null) {
      setState(() => result = response['result']! as String);
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final task = widget.task;
    return Scaffold(
      backgroundColor: theme.colorScheme.surface,
      appBar: AppBar(title: Text(task.title)),
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.fromLTRB(20, 12, 20, 36),
          children: [
            if (widget.account.needsSignIn)
              const Text('Return to the account and sign in to Fortuneo.')
            else if (task.current && !current)
              const Text(
                'Select a current account and refresh its balance first.',
              )
            else ...[
              if (task == BankTask.inbox && message == null)
                TextButton.icon(
                  onPressed: busy
                      ? null
                      : () => openTask(
                          context,
                          widget.account,
                          widget.reader,
                          BankTask.contact,
                        ),
                  icon: const Icon(Icons.edit_note_rounded),
                  label: const Text('Write to Fortuneo'),
                ),
              if (message case final data?) ...[
                Text(
                  data['title']! as String,
                  style: theme.textTheme.headlineSmall,
                ),
                const SizedBox(height: 18),
                Text(data['text']! as String, style: theme.textTheme.bodyLarge),
                const SizedBox(height: 20),
                OutlinedButton(
                  onPressed: load,
                  child: const Text('Back to inbox'),
                ),
              ] else ...[
                if (busy) const LinearProgressIndicator(),
                if (error case final notice?)
                  Text(
                    notice,
                    style: TextStyle(color: theme.colorScheme.error),
                  ),
                if (result case final notice?)
                  Text(notice, style: theme.textTheme.titleMedium),
                if (!busy && rows.isEmpty && error == null && result == null)
                  const Text('No entries to display.'),
                if (task == BankTask.contact && rows.isNotEmpty)
                  const Text(
                    'Select a topic. Only messages that need no attachments are supported.',
                  ),
                if (task.current)
                  Text(
                    'For the current account selected on the balance screen.',
                    style: theme.textTheme.bodyMedium,
                  ),
                const SizedBox(height: 12),
                for (final (i, row) in rows.indexed) ...[
                  ListTile(
                    contentPadding: EdgeInsets.zero,
                    title: Text(row['title']! as String),
                    subtitle: row['detail'] == null
                        ? null
                        : Text(row['detail']! as String),
                    leading: row['unread'] == true
                        ? Icon(
                            Icons.mark_email_unread_outlined,
                            color: theme.colorScheme.primary,
                          )
                        : null,
                    trailing: row['edit'] == null
                        ? null
                        : const Icon(Icons.chevron_right),
                    onTap: busy || row['edit'] == null ? null : () => select(i),
                  ),
                  const Divider(),
                ],
                if (!busy)
                  OutlinedButton.icon(
                    onPressed: load,
                    icon: const Icon(Icons.refresh),
                    label: const Text('Reload list'),
                  ),
              ],
            ],
          ],
        ),
      ),
    );
  }
}

class _Editor extends StatefulWidget {
  const _Editor(this.row);
  final Json row;
  @override
  State<_Editor> createState() => _EditorState();
}

class _EditorState extends State<_Editor> {
  String input = '';
  late bool block = widget.row['block'] == true;
  late bool notify = widget.row['notify'] == true;
  @override
  Widget build(BuildContext context) {
    final row = widget.row;
    final amount = row['edit'] == 'amount';
    final region = row['edit'] == 'region';
    final valid = region
        ? (block != row['block'] || notify != row['notify'])
        : amount
        ? euroCents(input) != null
        : input.trim().isNotEmpty;
    return SafeArea(
      child: SingleChildScrollView(
        padding: EdgeInsets.fromLTRB(
          24,
          0,
          24,
          24 + MediaQuery.viewInsetsOf(context).bottom,
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(
              row['title']! as String,
              style: Theme.of(context).textTheme.headlineSmall,
            ),
            if (!region) Text(row['detail']! as String),
            const SizedBox(height: 18),
            if (region) ...[
              SwitchListTile(
                contentPadding: EdgeInsets.zero,
                title: const Text('Geographic blocking'),
                value: block,
                onChanged: (v) => setState(() => block = v),
              ),
              SwitchListTile(
                contentPadding: EdgeInsets.zero,
                title: const Text('Geographic alerts'),
                value: notify,
                onChanged: (v) => setState(() => notify = v),
              ),
            ] else
              TextField(
                autofocus: true,
                autocorrect: false,
                enableSuggestions: false,
                enableIMEPersonalizedLearning: false,
                decoration: InputDecoration(
                  labelText: amount ? 'New threshold' : 'Message',
                  suffixText: amount ? 'EUR' : null,
                ),
                keyboardType: amount
                    ? const TextInputType.numberWithOptions(decimal: true)
                    : TextInputType.multiline,
                maxLines: amount ? 1 : 6,
                maxLength: amount ? 13 : 2000,
                onChanged: (value) => setState(() => input = value),
              ),
            const SizedBox(height: 16),
            FilledButton(
              onPressed: !valid
                  ? null
                  : () => Navigator.pop(
                      context,
                      region ? jsonEncode([block, notify]) : input,
                    ),
              child: const Text('Review'),
            ),
            TextButton(
              onPressed: () => Navigator.pop(context),
              child: const Text('Cancel'),
            ),
          ],
        ),
      ),
    );
  }
}
