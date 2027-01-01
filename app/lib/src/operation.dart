import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'account.dart';
import 'engine.dart';
import 'format.dart';
import 'model.dart';
import 'otp.dart';
import 'services.dart';

enum Operation {
  transfer('New transfer'),
  card('Create virtual card'),
  status('Approval status');

  const Operation(this.title);
  final String title;
}

class OperationPage extends StatefulWidget {
  const OperationPage(
    this.account,
    this.reader,
    this.operation, {
    this.pair,
    this.limits = const [],
    this.recipient,
    this.amount = '',
    super.key,
  });
  final Account account;
  final FortuneoReader reader;
  final Operation operation;
  final Json? pair;
  final List<TransferLimit> limits;
  final String? recipient;
  final String amount;
  @override
  State<OperationPage> createState() => _OperationState();
}

class _OperationState extends State<OperationPage> with WidgetsBindingObserver {
  static const journal = MethodChannel('hoardling/operation');
  bool busy = true;
  bool pending = false;
  bool ready = false;
  String? error;
  String? state;
  String? summary;
  Json? codePrompt;
  String operationCode = '';
  int codeEpoch = 0;
  int? withdrawReview;
  String? withdrawSummary;
  String? orderStatus;
  String? transferNotice;
  Json? details;
  Timer? conceal;
  List<String> cards = [];
  int? selected;
  int? version;
  int months = 1;
  late final options =
      [
        for (final l in widget.limits)
          if (!l.inactive && (l.maximum ?? 0) > 0) l.label,
      ]..sort(
        (a, b) => [
          'Standard',
          'Instant',
          'Scheduled',
        ].indexOf(a).compareTo(['Standard', 'Instant', 'Scheduled'].indexOf(b)),
      );
  late String timing = options.first;
  DateTime? day;
  String? repeat;
  String? purpose;
  Future<void> choosePurpose() => run(() async {
    final reply = await send({'op': 'purposes'});
    if (!mounted || !foreground) return;
    final options = (reply['purposes']! as List).cast<String>();
    final answer = await showModalBottomSheet<String>(
      context: context,
      useSafeArea: true,
      builder: (ctx) => SafeArea(
        child: ListView(
          shrinkWrap: true,
          children: [
            ListTile(
              title: const Text('No purpose selected'),
              onTap: () => Navigator.pop(ctx, ''),
            ),
            for (final name in options)
              ListTile(
                title: Text(name),
                onTap: () => Navigator.pop(ctx, name),
              ),
          ],
        ),
      ),
    );
    if (answer != null) purpose = answer.isEmpty ? null : answer;
  });
  String get date => day!.toIso8601String().substring(0, 10);

  Future<void> pickDate() async {
    final today = DateUtils.dateOnly(DateTime.now());
    final first = DateUtils.addDaysToDate(today, 1);
    final month = DateTime(today.year, today.month + 3);
    final last = repeat == null
        ? DateTime(
            month.year,
            month.month,
            today.day.clamp(
              1,
              DateUtils.getDaysInMonth(month.year, month.month),
            ),
          )
        : DateTime(9999, 12, 31);
    final chosen = await showDatePicker(
      context: context,
      firstDate: first,
      lastDate: last,
      initialDate: day != null && !day!.isBefore(first) && !day!.isAfter(last)
          ? day
          : first,
    );
    if (mounted && chosen != null) setState(() => day = chosen);
  }

  List<Widget> timingControls() => [
    const SizedBox(height: 18),
    DropdownButtonFormField<String>(
      initialValue: timing,
      decoration: const InputDecoration(labelText: 'Execution'),
      items: [
        for (final option in options)
          DropdownMenuItem(value: option, child: Text(option)),
      ],
      onChanged: busy
          ? null
          : (value) => setState(() {
              timing = value!;
              day = null;
              repeat = null;
            }),
    ),
    if (timing == 'Instant')
      const Text(
        'Fortuneo checks eligibility for the exact amount before submission.',
      ),
    if (timing == 'Scheduled') ...[
      const SizedBox(height: 12),
      DropdownButtonFormField<String>(
        initialValue: repeat ?? 'once',
        decoration: const InputDecoration(labelText: 'Repeat'),
        items: const [
          DropdownMenuItem(value: 'once', child: Text('Once')),
          DropdownMenuItem(value: 'MONTHLY', child: Text('Monthly')),
          DropdownMenuItem(value: 'QUARTERLY', child: Text('Quarterly')),
          DropdownMenuItem(value: 'BIANNUAL', child: Text('Every six months')),
          DropdownMenuItem(value: 'YEARLY', child: Text('Yearly')),
        ],
        onChanged: busy
            ? null
            : (v) => setState(() {
                repeat = v == 'once' ? null : v;
                day = null;
              }),
      ),
      OutlinedButton.icon(
        icon: const Icon(Icons.calendar_today_outlined),
        onPressed: busy ? null : pickDate,
        label: Text(day == null ? 'Choose first date' : displayDate(day!)),
      ),
      if (repeat != null)
        const Text(
          'Repeats until cancelled. Use Fortuneo to change or cancel this order.',
        ),
    ],
  ];
  late String amount = widget.amount;
  String reference = '';
  bool get card => widget.operation == Operation.card;
  bool get foreground =>
      mounted &&
      WidgetsBinding.instance.lifecycleState == AppLifecycleState.resumed;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) start();
    });
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState lifecycle) {
    if (lifecycle != AppLifecycleState.resumed && details != null) hide();
    if (lifecycle != AppLifecycleState.resumed && codePrompt != null) {
      setState(() {
        operationCode = '';
        codeEpoch++;
      });
    }
  }

  void hide() {
    conceal?.cancel();
    if (mounted) setState(() => details = null);
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    conceal?.cancel();
    details = null;
    super.dispose();
  }

  Future<Json> send(Json request) =>
      widget.account.service(() => widget.reader.action(request));

  Future<void> run(Future<void> Function() task) async {
    if (busy) return;
    setState(() {
      busy = true;
      error = null;
    });
    try {
      await task();
    } catch (e) {
      if (mounted) {
        setState(
          () => error = pending
              ? 'Outcome unknown. Check Fortuneo before starting another operation.'
              : e is Problem
              ? e.message
              : 'Could not check the operation. Please try again.',
        );
      }
    } finally {
      if (mounted) setState(() => busy = false);
    }
  }

  Future<void> start() async {
    busy = false;
    await run(() async {
      pending = (await journal.invokeMethod<bool>('pending'))!;
      if (!mounted) return;
      if (!pending && card) {
        final reply = await send({'op': 'card_sources'});
        cards = (reply['cards']! as List).cast<String>();
        version = reply['version']! as int;
      }
      ready = true;
    });
  }

  Future<bool> confirm(String title, String summary, String action) async {
    final accepted = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        scrollable: true,
        title: Text(title),
        content: Text(summary),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx, false),
            child: const Text('Cancel'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(ctx, true),
            child: Text(action),
          ),
        ],
      ),
    );
    return accepted == true && foreground;
  }

  Future<void> review() => run(() async {
    final minor = euroCents(amount)!;
    final draft = await send(
      card
          ? {
              'op': 'prepare_card',
              'version': version,
              'index': selected,
              'minor': minor,
              'months': months,
            }
          : {
              'op': 'prepare_transfer',
              ...widget.pair!,
              'minor': minor,
              'reference': reference.trim(),
              if (purpose != null) 'purpose': purpose,
              'timing': timing == 'Scheduled'
                  ? {
                      'kind': 'calendar',
                      'date': date,
                      if (repeat != null) 'period': repeat,
                    }
                  : {'kind': timing.toLowerCase()},
            },
    );
    if (!foreground) return;
    final accepted = await confirm(
      card ? 'Review virtual card' : 'Review transfer',
      '${draft['summary']}\n\nThis sends a real request to Fortuneo. Verify the details in the bank approval prompt before approving.',
      card ? 'Request virtual card' : 'Submit transfer',
    );
    if (!accepted) {
      if (foreground) {
        await send({'op': 'discard'});
        if (mounted && card) {
          final reply = await send({'op': 'card_sources'});
          selected = null;
          cards = (reply['cards']! as List).cast<String>();
          version = reply['version']! as int;
        }
      }
      return;
    }
    final reserved = await journal.invokeMethod<bool>('reserve');
    pending = true;
    if (reserved != true || !foreground) return;
    final response = await send({'op': 'submit', 'review': draft['review']});
    updateApproval(response);
  });

  void updateApproval(Json response) {
    state = response['state']! as String;
    transferNotice = response['notice'] as String?;
    operationCode = '';
    codeEpoch++;
    codePrompt = response['codeReview'] != null ? response : null;
    summary = response['summary'] as String?;
    withdrawReview = response['withdrawReview'] as int?;
    withdrawSummary = response['withdrawSummary'] as String?;
  }

  Future<void> operationChallenge(Json prompt, {int? index}) => run(() async {
    final sending = index != null;
    final epoch = codeEpoch;
    final summary = prompt['codeSummary']! as String;
    final number = sending
        ? (prompt['phones']! as List)[index]
        : prompt['phone'];
    if (!await confirm(
          sending ? 'Request an operation code?' : 'Approve this operation?',
          sending
              ? '$summary\n\nSend a code to $number for this operation.'
              : '$summary\n\nOnly approve if the operation matches the SMS sent to $number.',
          sending ? 'Send code' : 'Approve operation',
        ) ||
        epoch != codeEpoch) {
      return;
    }
    final request = <String, Object?>{
      'op': sending ? 'request_operation_code' : 'confirm_operation_code',
      'review': prompt['codeReview'],
      if (sending) 'index': index else 'code': operationCode,
    };
    setState(() {
      operationCode = '';
      codePrompt = null;
      state = null;
    });
    try {
      final reply = await send(request);
      updateApproval(reply);
    } finally {
      request.remove('code');
    }
  });

  Future<void> checkOrder() => run(() async {
    orderStatus = null;
    final response = await send({'op': 'order_status'});
    orderStatus = response['status']! as String;
  });

  Future<void> check() => run(() async {
    hide();
    state = null;
    operationCode = '';
    codePrompt = null;
    withdrawReview = null;
    final response = await send({'op': 'approval'});
    updateApproval(response);
  });

  Future<void> withdraw() => run(() async {
    final review = withdrawReview;
    if (review == null ||
        !await confirm(
          'Withdraw this approval request?',
          '$withdrawSummary\n\nFortuneo will receive a request to stop the pending approval. This cannot reverse a payment, cancel a scheduled order or delete an issued card.',
          'Withdraw approval',
        )) {
      return;
    }
    withdrawReview = null;
    state = null;
    final response = await send({'op': 'withdraw_approval', 'review': review});
    updateApproval(response);
  });

  Future<void> reveal() => run(() async {
    final reply = await send({'op': 'reveal'});
    if (!foreground) return;
    details = reply;
    conceal = Timer(const Duration(seconds: 30), hide);
  });

  Future<void> resolve() => run(() async {
    hide();
    if (!await confirm(
      'Checked in Fortuneo?',
      'Only clear this warning after you have verified the outcome in Fortuneo. This ends access to any new card details here. It cannot cancel an operation.',
      'I verified the outcome',
    )) {
      return;
    }
    if (!widget.account.needsSignIn) await send({'op': 'reconciled'});
    if (!foreground || await journal.invokeMethod<bool>('resolve') != true) {
      throw StateError('unresolved');
    }
    if (mounted) Navigator.pop(context);
  });

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final minor = euroCents(amount);
    final valid =
        minor != null &&
        (card
            ? selected != null && minor >= 100 && minor <= 9999999
            : (timing != 'Scheduled' || day != null) &&
                  RegExp(
                    r"^[A-Za-z0-9 .,'()+/?:-]{1,140}$",
                  ).hasMatch(reference.trim()));
    return Scaffold(
      appBar: AppBar(
        title: Text(pending ? Operation.status.title : widget.operation.title),
      ),
      body: SafeArea(
        child: SingleChildScrollView(
          padding: const EdgeInsets.fromLTRB(22, 16, 22, 44),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              if (busy) const Text('Checking operation…'),
              if (error case final notice?)
                Text(notice, style: TextStyle(color: theme.colorScheme.error)),
              if (pending) ...[
                Icon(
                  state == 'transfer_notice'
                      ? Icons.warning_amber_rounded
                      : Icons.verified_user_outlined,
                  size: 44,
                  color: theme.colorScheme.primary,
                ),
                const SizedBox(height: 18),
                Text(switch (state) {
                  'transfer_notice' => 'Check this transfer',
                  'pending' => 'Waiting for Fortuneo',
                  'choose_code' => 'Choose an SMS number',
                  'enter_code' => 'Enter the operation code',
                  'approval_canceled' => 'Approval cancelled',
                  'approval_expired' => 'Approval expired',
                  'instant_pending' => 'Delivery pending',
                  'instant_received' => 'Payment received',
                  'instant_failed' => 'Payment failed',
                  'transfer_approved' => 'Approval received',
                  'card_approved' => 'Virtual card approved',
                  _ => 'Check your last request',
                }, style: theme.textTheme.headlineSmall),
                const SizedBox(height: 12),
                Text(switch (state) {
                  'transfer_notice' =>
                    '$transferNotice\n\nCheck the outcome in Fortuneo before starting another request. Hoardling will not retry this transfer.',
                  'choose_code' =>
                    'Fortuneo offers an SMS code for this operation. Check the details before requesting it.',
                  'enter_code' =>
                    'Use only the six-digit code for this operation. Never use a sign-in code.',
                  'approval_canceled' || 'approval_expired' =>
                    'Fortuneo closed the approval request. Verify the operation in Fortuneo before clearing this warning or starting another request.',
                  'instant_pending' =>
                    'The receiving bank has not confirmed delivery. Check status again before taking any action.',
                  'instant_received' =>
                    'Fortuneo reports that the recipient received the instant transfer.',
                  'instant_failed' =>
                    'Fortuneo reports a failed instant transfer. Check your account before trying again.',
                  'transfer_approved' =>
                    'Fortuneo validated the approval. Check your account for execution and settlement before sending another transfer.',
                  'card_approved' =>
                    'Reveal the card only in private. Details hide after 30 seconds or when you leave the app.',
                  _ =>
                    'Check the approval in the Fortuneo app. Return here and check status. If the session ended, verify the result directly with Fortuneo. Avoid submitting twice.',
                }),
                const SizedBox(height: 20),
                if (codePrompt case final prompt?) ...[
                  Text(
                    prompt['codeSummary']! as String,
                    style: theme.textTheme.titleMedium,
                  ),
                  const SizedBox(height: 16),
                  if (prompt['phones'] case final List phones)
                    for (final (index, number) in phones.cast<String>().indexed)
                      OutlinedButton.icon(
                        onPressed: busy
                            ? null
                            : () => operationChallenge(prompt, index: index),
                        icon: const Icon(Icons.sms_outlined),
                        label: Text(number),
                      )
                  else ...[
                    Text('Sent to ${prompt['phone']}'),
                    const SizedBox(height: 12),
                    OtpFields(
                      key: ValueKey(codeEpoch),
                      allowAutofill: false,
                      onChanged: (v) => setState(() => operationCode = v),
                    ),
                    const SizedBox(height: 16),
                    FilledButton(
                      onPressed: busy || operationCode.length != 6
                          ? null
                          : () => operationChallenge(prompt),
                      child: const Text('Review approval'),
                    ),
                  ],
                ],
                if (summary case final text?)
                  ExpansionTile(
                    tilePadding: EdgeInsets.zero,
                    title: const Text('Reviewed transfer'),
                    expandedCrossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [Text(text), const SizedBox(height: 12)],
                  ),
                if (state == 'transfer_approved') ...[
                  if (orderStatus case final status?) ...[
                    Text(
                      'Fortuneo order · $status',
                      style: theme.textTheme.titleMedium,
                    ),
                    const Text(
                      'This status applies to the order. It does not confirm receipt by the beneficiary.',
                    ),
                  ],
                  if (!widget.account.needsSignIn)
                    FilledButton(
                      onPressed: busy ? null : checkOrder,
                      child: const Text('Check order status'),
                    ),
                ],
                if (details case final data?) ...[
                  VirtualDetails(data),
                  FilledButton(onPressed: hide, child: const Text('Hide card')),
                ] else if (state == 'card_approved')
                  FilledButton(
                    onPressed: busy ? null : reveal,
                    child: const Text('Reveal card'),
                  )
                else if (!const {
                      'transfer_notice',
                      'instant_received',
                      'instant_failed',
                      'approval_canceled',
                      'approval_expired',
                      'transfer_approved',
                    }.contains(state) &&
                    !widget.account.needsSignIn)
                  FilledButton(
                    onPressed: busy ? null : check,
                    child: const Text('Check status'),
                  ),
                if (state == 'pending' &&
                    withdrawReview != null &&
                    withdrawSummary != null &&
                    !widget.account.needsSignIn)
                  OutlinedButton(
                    onPressed: busy ? null : withdraw,
                    child: const Text('Withdraw pending approval'),
                  ),
                if (state != 'pending')
                  TextButton(
                    onPressed: busy ? null : resolve,
                    child: const Text('I checked in Fortuneo'),
                  ),
              ] else if (ready) ...[
                if (widget.operation == Operation.status)
                  const Text(
                    'No operation awaiting verification on this device.',
                  )
                else if (card && cards.isEmpty)
                  const Text('No eligible cards returned by Fortuneo.')
                else ...[
                  if (card) ...[
                    DropdownButtonFormField<int>(
                      key: ValueKey(version),
                      isExpanded: true,
                      decoration: const InputDecoration(
                        labelText: 'Source card',
                      ),
                      items: [
                        for (final (i, name) in cards.indexed)
                          DropdownMenuItem(value: i, child: Text(name)),
                      ],
                      onChanged: busy
                          ? null
                          : (v) => setState(() => selected = v),
                    ),
                    const SizedBox(height: 18),
                    DropdownButtonFormField<int>(
                      initialValue: months,
                      decoration: const InputDecoration(labelText: 'Validity'),
                      items: [
                        for (var n = 1; n <= 24; n++)
                          DropdownMenuItem(
                            value: n,
                            child: Text(n == 1 ? '1 month' : '$n months'),
                          ),
                      ],
                      onChanged: busy
                          ? null
                          : (v) => setState(() => months = v!),
                    ),
                  ] else ...[
                    Text(widget.recipient!, style: theme.textTheme.titleLarge),
                    const Text(
                      'Fortuneo will check the selected beneficiary’s name and transfer limits before review.',
                    ),
                    ...timingControls(),
                  ],
                  const SizedBox(height: 18),
                  TextFormField(
                    initialValue: amount,
                    enabled: !busy,
                    keyboardType: const TextInputType.numberWithOptions(
                      decimal: true,
                    ),
                    decoration: InputDecoration(
                      labelText: card ? 'Maximum amount' : 'Amount',
                      suffixText: '€',
                      helperText: card
                          ? '${money(100, 'EUR', 2)} to ${money(9999999, 'EUR', 2)}'
                          : null,
                    ),
                    onChanged: (v) => setState(() => amount = v),
                  ),
                  if (!card) ...[
                    const SizedBox(height: 18),
                    TextField(
                      enabled: !busy,
                      maxLength: 140,
                      autocorrect: false,
                      enableSuggestions: false,
                      enableIMEPersonalizedLearning: false,
                      decoration: const InputDecoration(
                        labelText: 'Reference',
                        helperText:
                            'Letters A-Z, digits and simple punctuation',
                      ),
                      onChanged: (v) => setState(() => reference = v),
                    ),
                    ListTile(
                      contentPadding: EdgeInsets.zero,
                      title: const Text('Destination des fonds'),
                      subtitle: Text(purpose ?? 'Optional transfer purpose'),
                      trailing: const Icon(Icons.expand_more),
                      onTap: busy ? null : choosePurpose,
                    ),
                  ],
                  const SizedBox(height: 26),
                  FilledButton.icon(
                    onPressed: !valid || busy ? null : review,
                    icon: const Icon(Icons.fact_check_outlined),
                    label: Text(
                      card ? 'Review virtual card' : 'Review transfer',
                    ),
                  ),
                ],
              ],
            ],
          ),
        ),
      ),
    );
  }
}

class VirtualDetails extends StatelessWidget {
  const VirtualDetails(this.data, {super.key});
  final Json data;
  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        ExcludeSemantics(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                (data['number']! as String)
                    .replaceAllMapped(RegExp('.{4}'), (m) => '${m[0]} ')
                    .trim(),
                style: theme.textTheme.titleLarge,
              ),
              Text(
                "Expires ${bankDate(data['expiry']! as String)}   CVV ${data['code']}",
              ),
            ],
          ),
        ),
        if (data['active'] == false)
          const Text('Fortuneo reports this card as inactive.'),
      ],
    );
  }
}
