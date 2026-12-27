import 'dart:math' as math;
import 'package:flutter/material.dart';
import 'theme.dart';

class Dragon extends StatefulWidget {
  const Dragon({required this.busy, this.size = 214, super.key});

  final bool busy;
  final double size;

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
      builder: (context, child) => SizedBox.square(
        dimension: widget.size,
        child: Stack(
          alignment: Alignment.center,
          children: [
            Positioned.fill(
              child: Transform.rotate(
                angle: _breath.value * .18,
                child: const Engraving(seal: true),
              ),
            ),
            Transform.translate(
              offset: Offset(0, -_breath.value * 3),
              child: child,
            ),
          ],
        ),
      ),
      child: Image.asset('assets/dragon.webp', width: widget.size * .54),
    ),
  );
}

class Engraving extends StatelessWidget {
  const Engraving({this.seal = false, super.key});
  final bool seal;
  @override
  Widget build(BuildContext context) =>
      RepaintBoundary(child: CustomPaint(painter: _Plate(seal)));
}

class _Plate extends CustomPainter {
  const _Plate(this.seal);
  final bool seal;
  @override
  void paint(Canvas canvas, Size size) {
    final radius = size.shortestSide / 2;
    canvas.translate(size.width / 2, size.height / 2);
    final pen = Paint()
      ..style = PaintingStyle.stroke
      ..strokeWidth = .7;
    for (final band in [0, 1]) {
      pen.color = (band == 0 ? Hoard.thread : Hoard.gold).withValues(
        alpha: seal
            ? .88
            : band == 0
            ? .48
            : .35,
      );
      for (var i = 0; i < 18; i++) {
        final path = Path();
        for (var j = 0; j <= 540; j++) {
          final t = j * math.pi / 270;
          final phase = i * math.pi / 17;
          final r =
              radius *
              ((band == 0 ? .806 : .637) +
                  .12 * math.cos(12 * t + phase) +
                  .066 * math.sin(6 * t - phase));
          final x = r * math.cos(t);
          final y = r * math.sin(t);
          if (j == 0) {
            path.moveTo(x, y);
          } else {
            path.lineTo(x, y);
          }
        }
        canvas.drawPath(path..close(), pen);
      }
    }
    if (seal) {
      canvas.drawCircle(Offset.zero, radius * .57, Paint()..color = Hoard.ink);
    }
    for (final factor in [.45, .47, .535, .575, .958, .985]) {
      pen.color = (seal ? Hoard.gold : Hoard.thread).withValues(
        alpha: seal ? .85 : .38,
      );
      canvas.drawCircle(Offset.zero, radius * factor, pen);
    }
  }

  @override
  bool shouldRepaint(_Plate old) => old.seal != seal;
}
