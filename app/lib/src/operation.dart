import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'account.dart';
import 'engine.dart';
import 'model.dart';
import 'services.dart';

enum Operation {
  transfer('Standard transfer'),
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
    this.recipient,
    this.amount = '',
    super.key,
  });
  final Account account;
  final FortuneoReader reader;
  final Operation operation;
  final Json? pair;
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
  Json? details;
  Timer? conceal;
  List<String> cards = [];
  int? selected;
  int? version;
  int months = 1;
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
    state = response['state']! as String;
  });

  Future<void> check() => run(() async {
    hide();
    state = null;
    final response = await send({'op': 'approval'});
    state = response['state']! as String;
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
            : RegExp(
                r"^[A-Za-z0-9 .,'()+-]{1,35}$",
              ).hasMatch(reference.trim()));
    return Scaffold(
      appBar: AppBar(
        title: Text(pending ? Operation.status.title : widget.operation.title),
      ),
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.fromLTRB(22, 16, 22, 44),
          children: [
            if (busy) const Text('Checking operation…'),
            if (error case final notice?)
              Text(notice, style: TextStyle(color: theme.colorScheme.error)),
            if (pending) ...[
              Icon(
                Icons.verified_user_outlined,
                size: 44,
                color: theme.colorScheme.primary,
              ),
              const SizedBox(height: 18),
              Text(switch (state) {
                'pending' => 'Waiting for Fortuneo',
                'transfer_approved' => 'Approval received',
                'card_approved' => 'Virtual card approved',
                _ => 'Check your last request',
              }, style: theme.textTheme.headlineSmall),
              const SizedBox(height: 12),
              Text(switch (state) {
                'transfer_approved' =>
                  'Fortuneo validated the approval. Check your account for execution and settlement before sending another transfer.',
                'card_approved' =>
                  'Reveal the card only in private. Details hide after 30 seconds or when you leave the app.',
                _ =>
                  'Check the approval in the Fortuneo app. Return here and check status. If the session ended, verify the result directly with Fortuneo. Avoid submitting twice.',
              }),
              const SizedBox(height: 20),
              if (details case final data?) ...[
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
                      Text("Expires ${data['expiry']}   CVV ${data['code']}"),
                    ],
                  ),
                ),
                if (data['active'] == false)
                  const Text('Fortuneo reports this card as inactive.'),
                FilledButton(onPressed: hide, child: const Text('Hide card')),
              ] else if (state == 'card_approved')
                FilledButton(
                  onPressed: busy ? null : reveal,
                  child: const Text('Reveal card'),
                )
              else if (state != 'transfer_approved' &&
                  !widget.account.needsSignIn)
                FilledButton(
                  onPressed: busy ? null : check,
                  child: const Text('Check status'),
                ),
              if (state != 'pending')
                TextButton(
                  onPressed: busy ? null : resolve,
                  child: const Text('I checked in Fortuneo'),
                ),
            ] else if (ready) ...[
              if (widget.operation == Operation.status)
                const Text('No operation awaiting verification on this device.')
              else if (card && cards.isEmpty)
                const Text('No eligible cards returned by Fortuneo.')
              else ...[
                if (card) ...[
                  DropdownButtonFormField<int>(
                    key: ValueKey(version),
                    isExpanded: true,
                    decoration: const InputDecoration(labelText: 'Source card'),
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
                    onChanged: busy ? null : (v) => setState(() => months = v!),
                  ),
                ] else ...[
                  Text(widget.recipient!, style: theme.textTheme.titleLarge),
                  const Text(
                    'Fortuneo will check the selected beneficiary’s name and transfer limits before review.',
                  ),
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
                    suffixText: 'EUR',
                    helperText: card ? '1.00 to 99,999.99 EUR' : null,
                  ),
                  onChanged: (v) => setState(() => amount = v),
                ),
                if (!card) ...[
                  const SizedBox(height: 18),
                  TextField(
                    enabled: !busy,
                    maxLength: 35,
                    autocorrect: false,
                    enableSuggestions: false,
                    enableIMEPersonalizedLearning: false,
                    decoration: const InputDecoration(
                      labelText: 'Reference',
                      helperText: 'Letters A-Z, digits and simple punctuation',
                    ),
                    onChanged: (v) => setState(() => reference = v),
                  ),
                ],
                const SizedBox(height: 26),
                FilledButton.icon(
                  onPressed: !valid || busy ? null : review,
                  icon: const Icon(Icons.fact_check_outlined),
                  label: Text(card ? 'Review virtual card' : 'Review transfer'),
                ),
              ],
            ],
          ],
        ),
      ),
    );
  }
}
