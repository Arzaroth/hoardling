import 'dart:async';
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:intl/intl.dart';

import 'account.dart';
import 'engine.dart';
import 'format.dart';
import 'theme.dart';
import 'services.dart';
import 'model.dart';
import 'operation.dart';
import 'otp.dart';

enum BankTask {
  manage('Manage virtual cards', Icons.credit_card_outlined),
  devices('Approval devices', Icons.phonelink_lock_rounded),
  requests('Pending requests', Icons.mark_email_unread_outlined),
  inbox('Inbox', Icons.mail_outline_rounded),
  contact('Write to Fortuneo', Icons.edit_note_rounded),
  thresholds('Alert thresholds', Icons.notifications_active_outlined),
  subscriptions('Account alerts', Icons.notifications_none_rounded, true),
  region('Geographic protection', Icons.public_rounded, true),
  contactless('Contactless status', Icons.contactless_outlined, true),
  online('Internet payments', Icons.shield_outlined, true),
  limits('Card limits', Icons.speed_rounded, true),
  orders('Scheduled transfers', Icons.event_repeat_rounded, true),
  payees('Edit beneficiaries', Icons.manage_accounts_outlined, true),
  external('External accounts', Icons.account_balance_outlined, true),
  mandates('Direct debit mandates', Icons.receipt_long_outlined, true),
  debits('Direct debit search', Icons.search_rounded, true),
  iban('Account IBAN', Icons.numbers_rounded, true),
  archive('Search bank history', Icons.manage_search_rounded, true),
  history('Export history', Icons.download_rounded, true),
  documents('Statements', Icons.description_outlined, true),
  upcoming(
    'Upcoming transfers and debits',
    Icons.calendar_month_outlined,
    true,
  ),
  authorizations('Pending card payments', Icons.credit_card_outlined, true),
  deferred('Deferred card payments', Icons.date_range_outlined, true),
  holds('Cheque holds', Icons.receipt_long_outlined, true);

  const BankTask(this.title, this.icon, [this.current = false]);
  final String title;
  final IconData icon;
  final bool current;
}

Future<void> openTask(
  BuildContext context,
  Account account,
  FortuneoReader reader,
  BankTask task,
) {
  return Navigator.push<void>(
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

class _WorkflowState extends State<WorkflowPage> with WidgetsBindingObserver {
  Json? details;
  Timer? conceal;
  void hide() {
    conceal?.cancel();
    if (mounted) setState(() => details = null);
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state != AppLifecycleState.resumed && details != null) hide();
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    conceal?.cancel();
    details = null;
    super.dispose();
  }

  List<Json> rows = [];
  int version = 0;
  int page = 1;
  bool unread = false;
  bool more = false;
  int? pages;
  int? total;
  int? unreadCount;

  String? get inboxSummary {
    final count = total;
    if (count == null) return null;
    final noun = count == 1 ? 'message' : 'messages';
    if (unread) return '$count unread $noun';
    final suffix = unreadCount == null ? '' : ' · $unreadCount unread';
    return '$count $noun$suffix';
  }

  String search = '';
  bool busy = false;
  String? error;
  String? result;
  Json? message;
  int opened = 0;

  bool get current =>
      widget.account.displayed?.product == 'current' &&
      widget.reader.lastReadAt == widget.account.reading?.receivedAt;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted &&
          widget.task != BankTask.history &&
          widget.task != BankTask.archive &&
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

  List<Json> creditors = [];
  Json debitFilter = {'minimum': 0, 'maximum': 0};

  Future<void> filterDebits() async {
    final filter = await showModalBottomSheet<Json>(
      context: context,
      isScrollControlled: true,
      useSafeArea: true,
      builder: (_) => _DebitFilters(creditors, debitFilter),
    );
    if (!mounted || filter == null) return;
    debitFilter = filter;
    await load();
  }

  List<String> documentTypes = [];
  String? documentType;
  String documentLimit = '20';
  String format = 'csv';
  late DateTimeRange dates = DateTimeRange(
    start: DateTime.now().subtract(const Duration(days: 30)),
    end: DateTime.now(),
  );
  String day(DateTime date) => DateFormat('dd/MM/yyyy').format(date);
  bool loaded = false;
  int direction = 0;
  void clearArchive() {
    loaded = false;
    rows = [];
    search = '';
    direction = 0;
    error = null;
  }

  Future<void> archive() async {
    setState(clearArchive);
    final reply = await run({
      'op': 'archive',
      'account': widget.account.selected,
      'start': day(dates.start),
      'end': day(dates.end),
    });
    if (!mounted || reply == null) return;
    setState(() {
      loaded = true;
      rows = (reply['rows']! as List).cast<Json>();
    });
  }

  Widget historyView(ThemeData theme) {
    final entries = rows.where((r) {
      final minor = r['minor']! as int;
      return (direction == 0 || minor.sign == direction) &&
          (matches(r) ||
              (r['day']! as String).contains(search) ||
              (r['value']! as String).contains(search) ||
              bankDate(r['day']! as String).contains(search) ||
              bankDate(r['value']! as String).contains(search));
    }).toList();
    return ListView.builder(
      padding: const EdgeInsets.fromLTRB(20, 12, 20, 36),
      itemCount: entries.length + 1,
      itemBuilder: (context, index) {
        if (index == 0) {
          return Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              const Text(
                'Search your current account by date range. History stays in memory while this screen is open.',
              ),
              const SizedBox(height: 16),
              datePicker(),
              const SizedBox(height: 8),
              FilledButton(
                onPressed: busy ? null : archive,
                child: Text(busy ? 'Loading…' : 'Load activity'),
              ),
              if (error case final notice?)
                Text(notice, style: TextStyle(color: theme.colorScheme.error)),
              if (loaded) ...[
                const SizedBox(height: 24),
                if (rows.isNotEmpty) ...[
                  TextField(
                    decoration: const InputDecoration(
                      labelText: 'Search label or date',
                      prefixIcon: Icon(Icons.search),
                    ),
                    enableIMEPersonalizedLearning: false,
                    autocorrect: false,
                    enableSuggestions: false,
                    onChanged: (v) =>
                        setState(() => search = v.trim().toLowerCase()),
                  ),
                  const SizedBox(height: 12),
                  SegmentedButton<int>(
                    showSelectedIcon: false,
                    segments: const [
                      ButtonSegment(value: 0, label: Text('All')),
                      ButtonSegment(value: -1, label: Text('Debits')),
                      ButtonSegment(value: 1, label: Text('Credits')),
                    ],
                    selected: {direction},
                    onSelectionChanged: (v) =>
                        setState(() => direction = v.single),
                  ),
                  const SizedBox(height: 16),
                ],
                Text(
                  rows.isEmpty
                      ? 'No activity in this range.'
                      : entries.isEmpty
                      ? 'No matching entries.'
                      : '${entries.length} of ${rows.length} entries',
                  style: theme.textTheme.labelLarge,
                ),
                const Divider(),
              ],
            ],
          );
        }
        final row = entries[index - 1];
        final minor = row['minor']! as int;
        final day = bankDate(row['day']! as String);
        final value = bankDate(row['value']! as String);
        return Padding(
          padding: const EdgeInsets.symmetric(vertical: 10),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                day == value ? day : '$day  ·  Value $value',
                style: theme.textTheme.bodySmall,
              ),
              const SizedBox(height: 4),
              Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Expanded(
                    child: Text(
                      row['title']! as String,
                      style: theme.textTheme.titleSmall,
                    ),
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Text(
                      money(minor, 'EUR', 2, sign: true),
                      textAlign: TextAlign.right,
                      style: theme.textTheme.titleMedium?.copyWith(
                        color: minor > 0 ? Hoard.of(context).credit : null,
                      ),
                    ),
                  ),
                ],
              ),
            ],
          ),
        );
      },
    );
  }

  Future<void> export() async {
    final reply = await run({
      'op': 'history',
      'account': widget.account.selected,
      'start': day(dates.start),
      'end': day(dates.end),
      'format': format,
    });
    if (!mounted || reply == null) return;
    await save(reply);
  }

  Future<void> save(Json reply, {bool pdf = false, String? attachment}) async {
    try {
      final data = base64Decode(reply['archive']! as String);
      try {
        await const MethodChannel('hoardling/export').invokeMethod<void>(
          attachment == null
              ? (pdf ? 'pdf' : 'save')
              : 'attachment_$attachment',
          data,
        );
      } finally {
        data.fillRange(0, data.length, 0);
      }
    } catch (_) {
      if (mounted) setState(() => error = 'Could not open the file picker.');
    }
  }

  Widget datePicker() => OutlinedButton.icon(
    icon: const Icon(Icons.calendar_today_outlined),
    label: Text('${day(dates.start)} – ${day(dates.end)}'),
    onPressed: busy
        ? null
        : () async {
            final range = await showDateRangePicker(
              context: context,
              firstDate: DateTime(1900),
              lastDate: DateTime.now(),
              initialDateRange: dates,
            );
            if (range != null && mounted) {
              setState(() {
                dates = range;
                if (widget.task == BankTask.archive) clearArchive();
              });
              if (widget.task == BankTask.documents) await load();
            }
          },
  );

  Future<void> load() async {
    setState(() {
      rows = [];
      message = null;
      result = null;
      more = false;
      pages = total = unreadCount = null;
      search = '';
    });
    final response = await run(
      widget.task == BankTask.debits
          ? {'op': 'debits', 'account': widget.account.selected, ...debitFilter}
          : widget.task == BankTask.documents
          ? {
              'op': 'statements',
              if (documentType != null) 'kind': documentType,
              'account': widget.account.selected,
              'start': day(dates.start),
              'end': day(dates.end),
            }
          : widget.task == BankTask.inbox
          ? {'op': 'mailbox', 'page': page, 'unread': unread}
          : {
              'op': 'open',
              'page': widget.task.name,
              'account': widget.account.selected,
            },
    );
    if (response == null) return;
    setState(() {
      version = response['version']! as int;
      more = response['more'] == true;
      if (widget.task == BankTask.inbox) {
        pages = response['pages'] as int?;
        total = response['total'] as int?;
        unreadCount = response['unreadCount'] as int?;
      }
      if (widget.task == BankTask.debits) {
        creditors = (response['creditors']! as List).cast<Json>();
      }
      if (widget.task == BankTask.documents) {
        documentTypes = (response['kinds'] as List? ?? []).cast<String>();
        documentLimit = response['limit'] as String? ?? '20';
      }
      rows = (response['rows']! as List).cast<Json>();
    });
  }

  bool matches(Json row) =>
      [row['title'], row['detail']].whereType<String>().any(
        (v) =>
            v.toLowerCase().contains(search) ||
            bankDetail(v).toLowerCase().contains(search),
      );

  Future<void> verifyDocument(int index, int challenge) async {
    var code = '';
    final answer = await showDialog<String>(
      context: context,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, update) => AlertDialog(
          scrollable: true,
          insetPadding: const EdgeInsets.symmetric(
            horizontal: 16,
            vertical: 24,
          ),
          title: const Text('Unlock statement'),
          content: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(rows[index]['title']! as String),
              const SizedBox(height: 12),
              const Text(
                'Only enter a Fortuneo code for opening this document.',
              ),
              const SizedBox(height: 16),
              OtpFields(onChanged: (value) => update(() => code = value)),
            ],
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(ctx),
              child: const Text('Cancel'),
            ),
            FilledButton(
              onPressed: code.length == 6
                  ? () => Navigator.pop(ctx, code)
                  : null,
              child: const Text('Verify document'),
            ),
          ],
        ),
      ),
    );
    code = '';
    if (!mounted) return;
    final reply = await run({
      'op': 'document_code',
      'version': version,
      'index': index,
      'challenge': challenge,
      'code': ?answer,
    });
    if (mounted && reply?['verified'] == true) {
      setState(() => result = 'Document unlocked. Tap it again to download.');
    }
  }

  Future<void> downloadFile(int file) async {
    final reply = await run({
      'op': 'attachment',
      'version': version,
      'index': opened,
      'file': file,
    });
    if (!mounted || reply == null) return;
    await save(reply, attachment: reply['extension']! as String);
  }

  Future<void> select(int index) async {
    final row = rows[index];
    if (row['edit'] == 'forecastDetail') {
      final reply = await run({
        'op': 'select',
        'version': version,
        'index': index,
      });
      if (!mounted || reply == null) return;
      await showModalBottomSheet<void>(
        context: context,
        isScrollControlled: true,
        useSafeArea: true,
        builder: (ctx) => _ForecastDetail(row, reply),
      );
      return;
    }
    if (row['edit'] == 'pdf') {
      result = null;
      final reply = await run({
        'op': 'select',
        'version': version,
        'index': index,
      });
      if (!mounted || reply == null) return;
      if (reply['challenge'] case final int challenge) {
        await verifyDocument(index, challenge);
      } else {
        await save(reply, pdf: true);
      }
      return;
    }
    if (row['edit'] == 'read') {
      final reply = await run({
        'op': 'select',
        'version': version,
        'index': index,
      });
      if (mounted && reply != null) {
        setState(() {
          opened = index;
          message = reply;
        });
      }
      return;
    }
    String? input;
    if (row['edit'] == 'cardAlert') {
      input = await showModalBottomSheet<String>(
        context: context,
        useSafeArea: true,
        isScrollControlled: true,
        builder: (_) => _CardAlert(row),
      );
      if (!mounted || input == null) return;
    } else if (row['edit'] == 'virtual') {
      input = await showModalBottomSheet<String>(
        context: context,
        useSafeArea: true,
        builder: (ctx) => SafeArea(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              ListTile(
                title: Text(row['title']! as String),
                subtitle: Text(bankDetail(row['detail']! as String)),
              ),
              ListTile(
                leading: const Icon(Icons.visibility_outlined),
                title: const Text('Reveal card'),
                onTap: () => Navigator.pop(ctx, 'reveal'),
              ),
              ListTile(
                leading: const Icon(Icons.receipt_long_outlined),
                title: const Text('Card purchases'),
                onTap: () => Navigator.pop(ctx, 'purchases'),
              ),
              ListTile(
                leading: const Icon(Icons.delete_outline),
                title: const Text('Delete virtual card'),
                textColor: Theme.of(ctx).colorScheme.error,
                onTap: () => Navigator.pop(ctx, 'delete'),
              ),
            ],
          ),
        ),
      );
      if (!mounted || input == null) return;
      if (input != 'delete') {
        final reply = await run({
          'op': 'virtual_card',
          'version': version,
          'index': index,
          'reveal': input == 'reveal',
        });
        if (!mounted ||
            reply == null ||
            WidgetsBinding.instance.lifecycleState !=
                AppLifecycleState.resumed) {
          return;
        }
        if (input == 'reveal') {
          setState(() => details = reply);
          conceal = Timer(const Duration(seconds: 30), hide);
        } else {
          await showCardPurchases(context, row['title']! as String, reply);
        }
        return;
      }
    } else {
      return edit(index, row);
    }
    await reviewChange(index, row, input);
  }

  Future<void> edit(int index, Json row) async {
    final files = <_Picked>[];
    try {
      final input = await showModalBottomSheet<String>(
        context: context,
        useSafeArea: true,
        isScrollControlled: true,
        builder: (_) => _Editor(row, files),
      );
      if (!mounted || input == null) return;
      await reviewChange(index, row, input, files);
    } finally {
      for (final file in files) {
        file.bytes.fillRange(0, file.bytes.length, 0);
      }
    }
  }

  Future<void> reviewChange(
    int index,
    Json row,
    String input, [
    List<_Picked> files = const [],
  ]) async {
    final deleting = row['edit'] == 'remove';
    final preview = await run({
      'op': files.isEmpty ? 'review' : 'compose',
      if (files.isNotEmpty)
        'files': [
          for (final file in files) [file.name, base64Encode(file.bytes)],
        ],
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
          deleting
              ? 'Delete this message?'
              : row['edit'] == 'virtual'
              ? 'Delete virtual card?'
              : row['edit'] == 'message'
              ? 'Review message'
              : 'Review change',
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
              deleting
                  ? 'Delete message'
                  : row['edit'] == 'virtual'
                  ? 'Permanently delete'
                  : row['edit'] == 'message'
                  ? 'Send message'
                  : 'Confirm change',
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
    setState(() {
      rows = [];
      message = null;
    });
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
    if (task == BankTask.archive && current && !widget.account.needsSignIn) {
      return Scaffold(
        backgroundColor: theme.colorScheme.surface,
        appBar: AppBar(title: Text(task.title)),
        body: SafeArea(child: historyView(theme)),
      );
    }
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
            else if (details case final shown?) ...[
              const Text(
                'These details hide after 30 seconds or when you leave the app.',
              ),
              const SizedBox(height: 20),
              VirtualDetails(shown),
              const SizedBox(height: 20),
              FilledButton(onPressed: hide, child: const Text('Hide card')),
            ] else if (task == BankTask.history) ...[
              const Text(
                'Save a ZIP from Fortuneo for the selected current account. The file is outside the app lock. Choose a private location.',
              ),
              const SizedBox(height: 20),
              datePicker(),
              const SizedBox(height: 18),
              SegmentedButton<String>(
                segments: [
                  for (final f in ['csv', 'qif', 'txt'])
                    ButtonSegment(value: f, label: Text(f.toUpperCase())),
                ],
                selected: {format},
                onSelectionChanged: busy
                    ? null
                    : (v) => setState(() => format = v.single),
              ),
              const SizedBox(height: 20),
              if (error case final notice?)
                Text(notice, style: TextStyle(color: theme.colorScheme.error)),
              FilledButton(
                onPressed: busy ? null : export,
                child: Text(busy ? 'Downloading…' : 'Download ZIP'),
              ),
            ] else ...[
              if (task == BankTask.debits)
                Wrap(
                  spacing: 8,
                  children: [
                    OutlinedButton.icon(
                      onPressed: busy ? null : filterDebits,
                      icon: const Icon(Icons.tune),
                      label: const Text('Filter direct debits'),
                    ),
                    if (debitFilter['creditor'] != null ||
                        debitFilter['minimum'] != 0 ||
                        debitFilter['maximum'] != 0)
                      TextButton(
                        onPressed: busy
                            ? null
                            : () {
                                debitFilter = {'minimum': 0, 'maximum': 0};
                                load();
                              },
                        child: const Text('Clear filters'),
                      ),
                  ],
                ),
              if (task == BankTask.documents) ...[
                datePicker(),
                if (documentTypes.isNotEmpty) ...[
                  const SizedBox(height: 8),
                  DropdownButtonFormField<String>(
                    key: ValueKey(documentType),
                    initialValue: documentType ?? '',
                    isExpanded: true,
                    decoration: const InputDecoration(
                      labelText: 'Document type',
                    ),
                    items: [
                      const DropdownMenuItem(
                        value: '',
                        child: Text('All documents'),
                      ),
                      for (final name in documentTypes)
                        DropdownMenuItem(
                          value: name,
                          child: Text(name, overflow: TextOverflow.ellipsis),
                        ),
                    ],
                    onChanged: busy
                        ? null
                        : (value) {
                            documentType = value == '' ? null : value;
                            load();
                          },
                  ),
                  const SizedBox(height: 12),
                ],
                Text(
                  'Up to $documentLimit results. Narrow the date range for more specific results. Save PDFs in a private location outside the app lock.',
                ),
                const SizedBox(height: 12),
              ],
              if (task == BankTask.inbox && message == null) ...[
                if (inboxSummary case final summary?)
                  Text(summary, style: theme.textTheme.titleMedium),
                Wrap(
                  alignment: WrapAlignment.spaceBetween,
                  children: [
                    FilterChip(
                      label: const Text('Unread only'),
                      selected: unread,
                      onSelected: busy
                          ? null
                          : (value) {
                              unread = value;
                              page = 1;
                              load();
                            },
                    ),
                    TextButton.icon(
                      onPressed: busy
                          ? null
                          : () async {
                              await Navigator.push<void>(
                                context,
                                MaterialPageRoute(
                                  builder: (_) => WorkflowPage(
                                    widget.account,
                                    widget.reader,
                                    BankTask.contact,
                                  ),
                                ),
                              );
                              if (mounted) await load();
                            },
                      icon: const Icon(Icons.edit_note_rounded),
                      label: const Text('Write to Fortuneo'),
                    ),
                  ],
                ),
              ],
              if (message case final data?) ...[
                if (data['tag'] case final String tag)
                  Text(
                    tag,
                    style: theme.textTheme.labelLarge?.copyWith(
                      color: theme.colorScheme.primary,
                    ),
                  ),
                Text(
                  data['title']! as String,
                  style: theme.textTheme.headlineSmall,
                ),
                if (data['date'] case final String date)
                  Text(bankDetail(date), style: theme.textTheme.bodySmall),
                const SizedBox(height: 18),
                Text(data['text']! as String, style: theme.textTheme.bodyLarge),
                const SizedBox(height: 20),
                if (busy) const LinearProgressIndicator(),
                if (error case final notice?)
                  Text(
                    notice,
                    style: TextStyle(color: theme.colorScheme.error),
                  ),
                if (data['files'] case final List files
                    when files.isNotEmpty) ...[
                  const Text(
                    'Save attachments outside the app lock. Choose a private location.',
                  ),
                  for (final (i, name) in files.cast<String>().indexed)
                    OutlinedButton.icon(
                      onPressed: busy ? null : () => downloadFile(i),
                      icon: const Icon(Icons.download_rounded),
                      label: Text(name),
                    ),
                ],
                if (data['reply'] == true)
                  FilledButton.icon(
                    onPressed: busy
                        ? null
                        : () => edit(opened, {
                            'title': data['title'],
                            'detail': 'Respond to Fortuneo',
                            'edit': 'message',
                            'reply': true,
                            'uploads': data['uploads'],
                          }),
                    icon: const Icon(Icons.reply),
                    label: const Text('Reply to request'),
                  ),
                OutlinedButton(
                  onPressed: busy ? null : load,
                  child: Text(
                    task == BankTask.requests
                        ? 'Back to requests'
                        : 'Back to inbox',
                  ),
                ),
                if (data['deletable'] == true)
                  TextButton.icon(
                    style: TextButton.styleFrom(
                      foregroundColor: theme.colorScheme.error,
                    ),
                    onPressed: busy
                        ? null
                        : () => reviewChange(opened, {
                            'edit': 'remove',
                          }, 'delete'),
                    icon: const Icon(Icons.delete_outline),
                    label: const Text('Delete from inbox'),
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
                  const Text('Choose a topic to see Fortuneo’s instructions.'),
                if (task.current)
                  Text(
                    'For the current account selected on the balance screen.',
                    style: theme.textTheme.bodyMedium,
                  ),
                const SizedBox(height: 12),
                if (rows.length > 1 && task != BankTask.inbox)
                  TextField(
                    decoration: const InputDecoration(
                      labelText: 'Filter entries',
                      prefixIcon: Icon(Icons.search),
                    ),
                    onChanged: (v) =>
                        setState(() => search = v.trim().toLowerCase()),
                  ),
                for (final (i, row) in rows.indexed)
                  if (matches(row)) ...[
                    if (row['minor'] is int)
                      _ForecastEntry(
                        row,
                        onTap: busy || row['edit'] == null
                            ? null
                            : () => select(i),
                      )
                    else if (row['options'] case final List amounts)
                      ExpansionTile(
                        key: ValueKey((version, i)),
                        tilePadding: EdgeInsets.zero,
                        title: Text(row['title']! as String),
                        subtitle: Text(
                          '${amounts.length} options from Fortuneo',
                        ),
                        childrenPadding: const EdgeInsets.only(bottom: 16),
                        children: [
                          const Text(
                            'These amounts require a request in Fortuneo. Your limits stay unchanged.',
                          ),
                          const SizedBox(height: 12),
                          Wrap(
                            spacing: 16,
                            runSpacing: 10,
                            children: [
                              for (final value in amounts.cast<int>())
                                Text(
                                  money(value, 'EUR', 2),
                                  style: theme.textTheme.titleMedium,
                                ),
                            ],
                          ),
                        ],
                      )
                    else
                      ListTile(
                        contentPadding: EdgeInsets.zero,
                        title: Text(row['title']! as String),
                        subtitle: row['tag'] is String
                            ? Text(
                                [
                                  row['tag'],
                                  if (row['detail'] case final String detail)
                                    bankDetail(detail),
                                ].whereType<String>().join(' · '),
                              )
                            : row['detail'] == null
                            ? null
                            : Text(bankDetail(row['detail']! as String)),
                        leading: row['unread'] == true
                            ? Icon(
                                Icons.mark_email_unread_outlined,
                                color: theme.colorScheme.primary,
                              )
                            : null,
                        trailing: row['edit'] == 'pdf'
                            ? const Icon(Icons.picture_as_pdf_outlined)
                            : row['edit'] == null
                            ? null
                            : const Icon(Icons.chevron_right),
                        onTap: busy || row['edit'] == null
                            ? null
                            : () => select(i),
                      ),
                    const Divider(),
                  ],
                if (search.isNotEmpty && !rows.any(matches))
                  const Text('No matching entries.'),
                if (task == BankTask.inbox && (more || page > 1))
                  Row(
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    children: [
                      IconButton(
                        tooltip: 'Previous page',
                        icon: const Icon(Icons.chevron_left),
                        onPressed: busy || page == 1
                            ? null
                            : () {
                                page--;
                                load();
                              },
                      ),
                      Text(
                        pages != null && pages! >= page
                            ? 'Page $page of $pages'
                            : 'Page $page',
                      ),
                      IconButton(
                        tooltip: 'Next page',
                        icon: const Icon(Icons.chevron_right),
                        onPressed: busy || !more
                            ? null
                            : () {
                                page++;
                                load();
                              },
                      ),
                    ],
                  ),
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

typedef _Picked = ({String name, Uint8List bytes});

class _Editor extends StatefulWidget {
  const _Editor(this.row, this.files);
  final List<_Picked> files;
  final Json row;
  @override
  State<_Editor> createState() => _EditorState();
}

class _EditorState extends State<_Editor> {
  bool picking = false;
  String? fileError;
  int get remaining =>
      10 * 1024 * 1024 -
      widget.files.fold<int>(0, (n, f) => n + f.bytes.length);
  Future<void> pick() async {
    setState(() {
      picking = true;
      fileError = null;
    });
    try {
      final file = await const MethodChannel(
        'hoardling/export',
      ).invokeMapMethod<String, Object?>('pick', remaining);
      if (file == null) return;
      final data = file['bytes']! as Uint8List;
      final name = file['name']! as String;
      if (!mounted ||
          data.isEmpty ||
          data.length > remaining ||
          widget.files.any((f) => f.name == name)) {
        data.fillRange(0, data.length, 0);
        if (mounted) {
          fileError = 'Choose a different file within the 10 MiB limit.';
        }
        return;
      }
      widget.files.add((name: name, bytes: data));
    } catch (_) {
      fileError = 'Could not read the file. Check its size and location.';
    } finally {
      if (mounted) setState(() => picking = false);
    }
  }

  String input = '';
  late String owner = widget.row['owner'] as String? ?? '';
  late String nickname = widget.row['nickname'] as String? ?? '';
  bool validOwner(String value) =>
      value.length <= 70 && RegExp(r"^[A-Za-z0-9 /:().,'+-]*$").hasMatch(value);
  bool validLabel(String value) =>
      value.length <= 40 &&
      RegExp(
        r"^[A-Za-z0-9À-ÿŒœŸ /:().,'+’ʼ°_&%@$£¥\u00a0\u1680\u2000-\u200a\u202f\u205f\u3000-]*$",
      ).hasMatch(value);
  late bool selected = widget.row['selected'] as bool? ?? false;
  late bool block = widget.row['block'] == true;
  late bool notify = widget.row['notify'] == true;
  @override
  Widget build(BuildContext context) {
    final row = widget.row;
    final amount = row['edit'] == 'amount';
    final region = row['edit'] == 'region';
    final payee = row['edit'] == 'payee';
    final control = row['edit'] == 'control';
    final valid = control
        ? selected != row['selected']
        : payee
        ? owner.trim().isNotEmpty &&
              validOwner(owner) &&
              validLabel(nickname) &&
              (owner.trim() != row['owner'] ||
                  nickname.trim() != row['nickname'])
        : region
        ? (block != row['block'] || notify != row['notify'])
        : amount
        ? euroCents(input) != null
        : !picking &&
              (input.trim().isNotEmpty ||
                  (row['reply'] == true && widget.files.isNotEmpty)) &&
              (row['required'] != true || widget.files.isNotEmpty);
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
            if (!region) Text(bankDetail(row['detail']! as String)),
            if (row['procedure'] case final String procedure)
              Padding(
                padding: const EdgeInsets.only(top: 12),
                child: Text(procedure),
              ),
            const SizedBox(height: 18),
            if (control)
              SwitchListTile(
                contentPadding: EdgeInsets.zero,
                title: Text(row['title']! as String),
                value: selected,
                onChanged: (v) => setState(() => selected = v),
              )
            else if (payee) ...[
              TextFormField(
                initialValue: owner,
                maxLength: 70,
                autocorrect: false,
                enableSuggestions: false,
                enableIMEPersonalizedLearning: false,
                decoration: InputDecoration(
                  labelText: 'Account holder',
                  errorText: validOwner(owner)
                      ? null
                      : 'Use A-Z, digits and simple punctuation.',
                ),
                onChanged: (v) => setState(() => owner = v),
              ),
              TextFormField(
                initialValue: nickname,
                maxLength: 40,
                autocorrect: false,
                enableSuggestions: false,
                enableIMEPersonalizedLearning: false,
                decoration: InputDecoration(
                  labelText: 'Personal label',
                  errorText: validLabel(nickname)
                      ? null
                      : 'Use letters, accents, digits and supported punctuation.',
                ),
                onChanged: (v) => setState(() => nickname = v),
              ),
            ] else if (region) ...[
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
                  suffixText: amount ? '€' : null,
                ),
                keyboardType: amount
                    ? const TextInputType.numberWithOptions(decimal: true)
                    : TextInputType.multiline,
                maxLines: amount ? 1 : 6,
                maxLength: amount ? 13 : 4000,
                onChanged: (value) => setState(() => input = value),
              ),
            if (row['uploads'] == true) ...[
              Text(
                row['required'] == true
                    ? 'Attachment required'
                    : 'Attachments (optional)',
                style: Theme.of(context).textTheme.titleSmall,
              ),
              const Text(
                'PDF, JPEG, PNG, BMP or TIFF · 10 MiB total. Files are sent only after confirmation.',
              ),
              for (final (i, file) in widget.files.indexed)
                ListTile(
                  contentPadding: EdgeInsets.zero,
                  title: Text(file.name),
                  subtitle: Text('${file.bytes.length} bytes'),
                  trailing: IconButton(
                    tooltip: 'Remove attachment',
                    onPressed: picking
                        ? null
                        : () => setState(() {
                            widget.files.removeAt(i);
                            file.bytes.fillRange(0, file.bytes.length, 0);
                          }),
                    icon: const Icon(Icons.close),
                  ),
                ),
              if (fileError case final error?)
                Text(
                  error,
                  style: TextStyle(color: Theme.of(context).colorScheme.error),
                ),
              OutlinedButton.icon(
                onPressed: picking || remaining <= 0 ? null : pick,
                icon: const Icon(Icons.attach_file),
                label: const Text('Attach file'),
              ),
            ],
            const SizedBox(height: 16),
            FilledButton(
              onPressed: !valid
                  ? null
                  : () => Navigator.pop(
                      context,
                      control
                          ? selected.toString()
                          : payee
                          ? jsonEncode([owner.trim(), nickname.trim()])
                          : region
                          ? jsonEncode([block, notify])
                          : input,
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

class _CardAlert extends StatelessWidget {
  const _CardAlert(this.row);
  final Json row;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final levels = (row['levels']! as List).cast<int>();
    final channels = (row['channels']! as List).cast<String>();
    final level = row['level'] as int?;
    return SafeArea(
      child: SingleChildScrollView(
        padding: const EdgeInsets.fromLTRB(24, 0, 24, 24),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(
              'ALL CARDS',
              style: theme.textTheme.labelMedium?.copyWith(
                color: theme.colorScheme.primary,
                letterSpacing: 1.8,
              ),
            ),
            const SizedBox(height: 8),
            Text(row['title']! as String, style: theme.textTheme.headlineSmall),
            const SizedBox(height: 8),
            const Text('Choose one change to review before saving.'),
            if (levels.isNotEmpty) ...[
              const SizedBox(height: 20),
              Text('Notify me above', style: theme.textTheme.titleMedium),
              const SizedBox(height: 8),
              Wrap(
                spacing: 8,
                runSpacing: 4,
                children: [
                  for (final value in levels)
                    ChoiceChip(
                      label: Text(money(value, 'EUR', 0)),
                      selected: level == value,
                      onSelected: (selected) {
                        if (selected) Navigator.pop(context, value.toString());
                      },
                    ),
                ],
              ),
              if (level == null)
                const Text(
                  'Set a threshold first or enable a channel starting at 0\u00a0€.',
                ),
            ],
            const SizedBox(height: 20),
            Text('Delivery', style: theme.textTheme.titleMedium),
            for (final (code, name, icon) in const [
              ('PUSH', 'Push notifications', Icons.notifications_outlined),
              ('MAIL', 'Email', Icons.mail_outline_rounded),
              ('SMS', 'SMS', Icons.sms_outlined),
            ])
              ListTile(
                contentPadding: EdgeInsets.zero,
                leading: Icon(icon),
                title: Text(name),
                trailing: Text(
                  channels.contains(code) ? 'Turn off' : 'Turn on',
                  style: theme.textTheme.labelLarge?.copyWith(
                    color: theme.colorScheme.primary,
                  ),
                ),
                onTap: () => Navigator.pop(context, code),
              ),
            if (row['smsPricing'] == true)
              Text(
                'Fortuneo charges for SMS below a 200\u00a0€ threshold.',
                style: theme.textTheme.bodyMedium?.copyWith(
                  color: theme.colorScheme.error,
                ),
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

class _DebitFilters extends StatefulWidget {
  const _DebitFilters(this.creditors, this.filter);
  final List<Json> creditors;
  final Json filter;
  @override
  State<_DebitFilters> createState() => _DebitFiltersState();
}

class _DebitFiltersState extends State<_DebitFilters> {
  late String creditor = widget.filter['creditor'] as String? ?? '';
  late String mandate = widget.filter['mandate'] as String? ?? '';
  late int minimum = widget.filter['minimum']! as int;
  late int maximum = widget.filter['maximum']! as int;

  Widget amount(String title, int current, ValueChanged<int> update) =>
      TextFormField(
        initialValue: current == 0 ? '' : current.toString(),
        keyboardType: TextInputType.number,
        inputFormatters: [
          FilteringTextInputFormatter.digitsOnly,
          LengthLimitingTextInputFormatter(9),
        ],
        decoration: InputDecoration(labelText: title, suffixText: '€'),
        onChanged: (text) => setState(() => update(int.tryParse(text) ?? 0)),
      );

  @override
  Widget build(BuildContext context) {
    final selected = widget.creditors
        .where((c) => c['code'] == creditor)
        .firstOrNull;
    final mandates = (selected?['mandates'] as List? ?? [])
        .cast<String>()
        .toSet();
    final valid = maximum == 0 || maximum >= minimum;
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
              'Filter direct debits',
              style: Theme.of(context).textTheme.headlineSmall,
            ),
            const SizedBox(height: 18),
            DropdownButtonFormField<String>(
              initialValue: creditor,
              isExpanded: true,
              decoration: const InputDecoration(labelText: 'Creditor'),
              items: [
                const DropdownMenuItem(value: '', child: Text('All creditors')),
                for (final item in widget.creditors)
                  DropdownMenuItem(
                    value: item['code']! as String,
                    child: Text(
                      "${item['name']} · ${item['code']}",
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
              ],
              onChanged: (v) => setState(() {
                creditor = v!;
                mandate = '';
              }),
            ),
            if (mandates.isNotEmpty) ...[
              const SizedBox(height: 14),
              DropdownButtonFormField<String>(
                key: ValueKey(creditor),
                initialValue: mandate,
                isExpanded: true,
                decoration: const InputDecoration(labelText: 'Mandate'),
                items: [
                  const DropdownMenuItem(
                    value: '',
                    child: Text('All mandates'),
                  ),
                  for (final value in mandates)
                    DropdownMenuItem(
                      value: value,
                      child: Text(value, overflow: TextOverflow.ellipsis),
                    ),
                ],
                onChanged: (v) => setState(() => mandate = v!),
              ),
            ],
            const SizedBox(height: 18),
            const Text('Whole euros. Leave blank for no limit.'),
            const SizedBox(height: 10),
            Row(
              children: [
                Expanded(child: amount('Minimum', minimum, (v) => minimum = v)),
                const SizedBox(width: 12),
                Expanded(child: amount('Maximum', maximum, (v) => maximum = v)),
              ],
            ),
            if (!valid)
              Text(
                'Maximum is below minimum.',
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            const SizedBox(height: 18),
            FilledButton(
              onPressed: !valid
                  ? null
                  : () => Navigator.pop(context, <String, Object?>{
                      if (creditor.isNotEmpty) 'creditor': creditor,
                      if (mandate.isNotEmpty) 'mandate': mandate,
                      'minimum': minimum,
                      'maximum': maximum,
                    }),
              child: const Text('Search direct debits'),
            ),
          ],
        ),
      ),
    );
  }
}

class _ForecastEntry extends StatelessWidget {
  const _ForecastEntry(this.row, {this.onTap, this.showArrow = true});
  final bool showArrow;
  final Json row;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final minor = row['minor']! as int;
    return InkWell(
      onTap: onTap,
      child: Padding(
        padding: const EdgeInsets.symmetric(vertical: 16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Row(
              children: [
                Expanded(
                  child: Text(
                    row['edit'] == 'forecastDetail'
                        ? bankDate(row['title']! as String)
                        : row['title']! as String,
                    style: theme.textTheme.titleMedium,
                  ),
                ),
                if (showArrow && row['edit'] != null)
                  const Icon(Icons.chevron_right),
              ],
            ),
            const SizedBox(height: 6),
            Wrap(
              alignment: WrapAlignment.spaceBetween,
              crossAxisAlignment: WrapCrossAlignment.center,
              spacing: 12,
              runSpacing: 4,
              children: [
                Text(
                  bankDetail(row['detail']! as String),
                  style: theme.textTheme.bodyMedium?.copyWith(
                    color: Hoard.of(context).quiet,
                  ),
                ),
                Text(
                  money(minor, 'EUR', 2, sign: true),
                  style: theme.textTheme.titleMedium?.copyWith(
                    fontFeatures: const [FontFeature.tabularFigures()],
                    color: minor > 0 ? Hoard.of(context).credit : null,
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

class _ForecastDetail extends StatelessWidget {
  const _ForecastDetail(this.row, this.data);
  final Json row;
  final Json data;

  @override
  Widget build(BuildContext context) {
    final lines = (data['info'] as List? ?? []).cast<String>();
    final items = (data['rows'] as List? ?? []).cast<Json>();
    return SafeArea(
      child: FractionallySizedBox(
        heightFactor: .82,
        child: Padding(
          padding: const EdgeInsets.fromLTRB(24, 0, 24, 16),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              _ForecastEntry(row, showArrow: false),
              const Divider(),
              Expanded(
                child: ListView.builder(
                  itemCount: items.isNotEmpty
                      ? items.length
                      : lines.isNotEmpty
                      ? lines.length
                      : 1,
                  itemBuilder: (_, index) {
                    if (items.isNotEmpty) return _ForecastEntry(items[index]);
                    return Padding(
                      padding: const EdgeInsets.symmetric(vertical: 8),
                      child: Text(
                        lines.isEmpty
                            ? 'No entries to display.'
                            : bankDetail(lines[index]),
                      ),
                    );
                  },
                ),
              ),
              OutlinedButton(
                onPressed: () => Navigator.pop(context),
                child: const Text('Close'),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

Future<void> showCardPurchases(
  BuildContext context,
  String title,
  Json reply,
) async {
  final purchases = (reply['rows']! as List).cast<Json>();
  await showDialog<void>(
    context: context,
    builder: (ctx) => AlertDialog(
      title: Text(title),
      scrollable: true,
      content: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          if (reply['totals'] case final Json totals) ...[
            for (final (label, field) in const [
              ('Initial amount', 'initial'),
              ('Purchases', 'purchases'),
              ('Remaining after purchases', 'remaining'),
            ])
              Padding(
                padding: const EdgeInsets.symmetric(vertical: 6),
                child: Row(
                  children: [
                    Expanded(child: Text(label)),
                    const SizedBox(width: 8),
                    Flexible(
                      child: Text(
                        money(totals[field]! as int, 'EUR', 2),
                        style: Theme.of(ctx).textTheme.titleMedium,
                        textAlign: TextAlign.end,
                      ),
                    ),
                  ],
                ),
              ),
            const Divider(),
          ],
          if (purchases.isEmpty) const Text('No purchases returned.'),
          for (final item in purchases)
            ListTile(
              contentPadding: EdgeInsets.zero,
              title: Text(item['title']! as String),
              subtitle: Text(bankDetail(item['detail']! as String)),
            ),
        ],
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(ctx),
          child: const Text('Close'),
        ),
      ],
    ),
  );
}
