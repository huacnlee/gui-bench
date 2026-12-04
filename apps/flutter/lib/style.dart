// The colors and shared styles of the spec (`apps/shared/dashboard.rs`).

import 'package:material_ui/material_ui.dart';

Color rgb(int value) => Color(0xff000000 | value);

const pageBg = 0xf3f4f6;
const cardBg = 0xffffff;
const textColor = 0x111827;
const muted = 0x6b7280;
const rule = 0xe5e7eb;
const shadow = 0x111827;
const sidebarBg = 0x111827;
const sidebarText = 0xd1d5db;
const sidebarMuted = 0x9ca3af;
const sidebarRule = 0x1f2937;
const navActive = 0x1f2937;
const navHover = 0x374151;
const navIcon = 0x4b5563;
const navIconActive = 0x818cf8;
const logo = 0x6366f1;
const badgeBg = 0xef4444;
const inputBg = 0xf9fafb;
const inputBorder = 0xd1d5db;
const primary = 0x4f46e5;
const secondaryBorder = 0xd1d5db;
const userColor = 0xf59e0b;
const spark = 0xc7d2fe;
const upBg = 0xdcfce7;
const upText = 0x166534;
const downBg = 0xfee2e2;
const downText = 0x991b1b;
const segmentTrack = 0xf3f4f6;
const grid = 0xeef0f3;
const bar = 0x6366f1;
const barPrevious = 0xc7d2fe;
const switchOff = 0xd1d5db;
const tableHeaderBg = 0xf9fafb;
const rowRule = 0xf3f4f6;
const rowHover = 0xeef2ff;
const track = 0xe5e7eb;
const menuHover = 0xf3f4f6;

/// A sans-serif text style: `size` px, `color`, and weight 400 (or 600 for semibold, 700 bold).
TextStyle ts(
  double size,
  int color, [
  FontWeight weight = FontWeight.w400,
  double? line,
]) => TextStyle(
  fontSize: size,
  color: rgb(color),
  fontWeight: weight,
  height: line == null ? null : line / size,
);

const semibold = FontWeight.w600;
const bold = FontWeight.w700;

/// The shadow of every card: offset (0, 4), blur 12, `SHADOW` at 10 % alpha.
const shadowCard = BoxShadow(
  offset: Offset(0, 4),
  blurRadius: 12,
  color: Color(0x1a111827),
);

/// The look of every card.
final cardDecoration = BoxDecoration(
  color: rgb(cardBg),
  borderRadius: BorderRadius.circular(12),
  boxShadow: const [shadowCard],
);

/// A circle of `size` in `color` with white initials.
Widget initialsCircle(double size, int color, String initials, double font) =>
    Container(
      width: size,
      height: size,
      alignment: Alignment.center,
      decoration: BoxDecoration(color: rgb(color), shape: BoxShape.circle),
      child: Text(initials, style: ts(font, 0xffffff, semibold)),
    );

/// A pill of height `height` with the text in 12 px semibold.
Widget pill(
  String label,
  int background,
  int foreground,
  double height,
  double padding,
) => Container(
  height: height,
  padding: EdgeInsets.symmetric(horizontal: padding),
  decoration: BoxDecoration(
    color: rgb(background),
    borderRadius: BorderRadius.circular(height / 2),
  ),
  child: Center(
    widthFactor: 1,
    child: Text(label, style: ts(12, foreground, semibold)),
  ),
);

/// The primary button: Material's `ElevatedButton` in `PRIMARY`, radius 8.
ButtonStyle primaryButton(Size size) => ElevatedButton.styleFrom(
  fixedSize: size,
  minimumSize: size,
  padding: EdgeInsets.zero,
  backgroundColor: rgb(primary),
  foregroundColor: Colors.white,
  shadowColor: rgb(shadow),
  elevation: 1,
  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
  textStyle: ts(14, 0xffffff, semibold),
);

/// The framework's switch: Material 3's `Switch`, whose track is 52x32 in a box 40 tall, held
/// at the track's size and scaled into the spec's 40x22 box (35.75x22, centered).
class BenchSwitch extends StatelessWidget {
  const BenchSwitch(this.on, {super.key});
  final ValueNotifier<bool> on;

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      width: 40,
      height: 22,
      child: FittedBox(
        child: SizedBox(
          width: 52,
          height: 32,
          child: ValueListenableBuilder(
            valueListenable: on,
            builder: (context, value, _) => Switch(
              value: value,
              onChanged: (v) => on.value = v,
              materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
              padding: EdgeInsets.zero,
              activeTrackColor: rgb(primary),
              inactiveTrackColor: rgb(switchOff),
              thumbColor: const WidgetStatePropertyAll(Colors.white),
              trackOutlineColor: const WidgetStatePropertyAll(
                Colors.transparent,
              ),
            ),
          ),
        ),
      ),
    );
  }
}
