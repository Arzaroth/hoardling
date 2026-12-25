import 'package:flutter/material.dart';

class Dragon extends StatefulWidget {
  const Dragon({required this.busy, super.key});

  final bool busy;

  @override
  State<Dragon> createState() => _DragonState();
}

class _DragonState extends State<Dragon> with SingleTickerProviderStateMixin {
  late final _breath = AnimationController(
    vsync: this,
    duration: const Duration(milliseconds: 700),
  );

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _follow();
  }

  @override
  void didUpdateWidget(Dragon old) {
    super.didUpdateWidget(old);
    if (old.busy != widget.busy) _follow();
  }

  void _follow() {
    if (widget.busy && !MediaQuery.disableAnimationsOf(context)) {
      _breath.repeat(reverse: true);
    } else {
      _breath.animateBack(0);
    }
  }

  @override
  void dispose() {
    _breath.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => ExcludeSemantics(
    child: AnimatedBuilder(
      animation: _breath,
      builder: (context, child) => Transform.scale(
        alignment: Alignment.bottomCenter,
        scaleY: 1 + 0.045 * Curves.easeInOut.transform(_breath.value),
        child: child,
      ),
      child: Image.asset('assets/dragon.webp', width: 230),
    ),
  );
}
