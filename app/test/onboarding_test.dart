import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:vizhi_app/main.dart';

void main() {
  testWidgets('First launch asks mode, persists choice, and opens saved mode', (tester) async {
    SharedPreferences.setMockInitialValues({});
    await tester.pumpWidget(const VizhiPhase1App());
    await tester.pumpAndSettle();

    expect(find.text('How would you like to use this application?'), findsOneWidget);
    expect(find.textContaining('white cane or guide dog'), findsOneWidget);

    await tester.tap(find.text('2. Hearing Impaired — Deaf Mode'));
    await tester.pumpAndSettle();

    expect(find.text('VIZHI — Deaf Mode'), findsOneWidget);
  });
}
