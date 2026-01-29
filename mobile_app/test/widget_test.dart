// This is a basic Flutter widget test.
//
// To perform an interaction with a widget in your test, use the WidgetTester
// utility in the flutter_test package. For example, you can send tap and scroll
// gestures. You can also use WidgetTester to find child widgets in the widget
// tree, read text, and verify that the values of widget properties are correct.

import 'package:flutter_test/flutter_test.dart';

import 'package:mobile_app/main.dart';

void main() {
  testWidgets('VoidPad app launches', (WidgetTester tester) async {
    // Build our app and trigger a frame.
    await tester.pumpWidget(const VoidPadApp());

    // Verify that the welcome screen shows
    expect(find.text('Welcome to VoidPad'), findsOneWidget);
    expect(find.text('Create New Vault'), findsOneWidget);
    expect(find.text('Open Existing Vault'), findsOneWidget);
  });
}
