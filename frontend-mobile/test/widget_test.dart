import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:pomodoro_tracker/screens/login_screen.dart';
import 'package:pomodoro_tracker/screens/timer_screen.dart';

void main() {
  testWidgets('Login screen renders Sign in buttons', (WidgetTester tester) async {
    await tester.pumpWidget(
      const ProviderScope(child: MaterialApp(home: LoginScreen())),
    );

    expect(find.text('Pomodoro Tracker'), findsOneWidget);
    expect(find.text('Sign in to track your pomodoros'), findsOneWidget);
    expect(find.text('Sign in with Google'), findsOneWidget);
    expect(find.text('Sign in with GitHub'), findsOneWidget);
  });

  testWidgets('Timer screen shows topic input when idle', (WidgetTester tester) async {
    await tester.pumpWidget(
      const ProviderScope(child: MaterialApp(home: TimerScreen())),
    );

    expect(find.text('What are you learning?'), findsOneWidget);
    expect(find.text('Start Pomodoro'), findsOneWidget);
  });

  testWidgets('Timer screen start button disabled with empty topic', (WidgetTester tester) async {
    await tester.pumpWidget(
      const ProviderScope(child: MaterialApp(home: TimerScreen())),
    );

    final buttonFinder = find.widgetWithText(ElevatedButton, 'Start Pomodoro');
    expect(buttonFinder, findsOneWidget);
    final button = tester.widget<ElevatedButton>(buttonFinder);
    expect(button.onPressed, isNull);
  });
}
