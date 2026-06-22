import 'dart:async';
import 'package:flutter/material.dart';
import 'package:flutter_local_notifications/flutter_local_notifications.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../api_client.dart';

const _workSeconds = 25 * 60;

final _notifications = FlutterLocalNotificationsPlugin();

enum TimerPhase { idle, focusing, workComplete, resting, restComplete }

class TimerState {
  final TimerPhase phase;
  final int secondsLeft;
  final String? sessionId;
  final String topic;
  final String? error;

  const TimerState({
    this.phase = TimerPhase.idle,
    this.secondsLeft = _workSeconds,
    this.sessionId,
    this.topic = '',
    this.error,
  });

  TimerState copyWith({
    TimerPhase? phase,
    int? secondsLeft,
    String? sessionId,
    String? topic,
    String? error,
  }) {
    return TimerState(
      phase: phase ?? this.phase,
      secondsLeft: secondsLeft ?? this.secondsLeft,
      sessionId: sessionId ?? this.sessionId,
      topic: topic ?? this.topic,
      error: error ?? this.error,
    );
  }
}

class TimerNotifier extends StateNotifier<TimerState> {
  Timer? _timer;

  TimerNotifier() : super(const TimerState()) {
    _initNotifications();
  }

  Future<void> _initNotifications() async {
    try {
      const androidSettings =
          AndroidInitializationSettings('@mipmap/ic_launcher');
      const iosSettings = DarwinInitializationSettings(
        requestAlertPermission: false,
        requestBadgePermission: false,
        requestSoundPermission: false,
      );
      await _notifications.initialize(
        const InitializationSettings(
          android: androidSettings,
          iOS: iosSettings,
        ),
      );
    } catch (_) {
      // Notifications not available in test environment
    }
  }

  void setTopic(String topic) {
    state = state.copyWith(topic: topic, error: null);
  }

  Future<void> start() async {
    final topic = state.topic.trim();
    if (topic.isEmpty) return;

    try {
      final data = await apiPost('/sessions', {'topic': topic});
      final sessionId = data['id'] as String;
      final workSeconds = data['work_duration_seconds'] as int;

      state = state.copyWith(
        phase: TimerPhase.focusing,
        secondsLeft: workSeconds,
        sessionId: sessionId,
        error: null,
      );

      _startCountdown(workSeconds, () {
        state = state.copyWith(phase: TimerPhase.workComplete);
        _showNotification(
          'Work complete!',
          'Time for a 5-minute rest.',
        );
      });
    } catch (e) {
      state = state.copyWith(error: e.toString());
    }
  }

  Future<void> completeWork() async {
    final sid = state.sessionId;
    if (sid == null) return;
    try {
      await apiPatch('/sessions/$sid', {'action': 'complete_work'});
    } catch (e) {
      state = state.copyWith(error: e.toString());
    }
  }

  Future<void> startRest() async {
    final sid = state.sessionId;
    if (sid == null) return;

    try {
      await completeWork();
      final data = await apiPatch('/sessions/$sid', {'action': 'start_rest'});
      final restSeconds = data['rest_duration_seconds'] as int;
      state = state.copyWith(
        phase: TimerPhase.resting,
        secondsLeft: restSeconds,
        error: null,
      );
      _startCountdown(restSeconds, () {
        state = state.copyWith(phase: TimerPhase.restComplete);
        _showNotification(
          'Rest complete!',
          'Ready for another pomodoro?',
        );
      });
    } catch (e) {
      state = state.copyWith(error: e.toString());
    }
  }

  Future<void> completeRest() async {
    final sid = state.sessionId;
    if (sid == null) return;
    try {
      await apiPatch('/sessions/$sid', {'action': 'complete_rest'});
    } catch (e) {
      state = state.copyWith(error: e.toString());
    }
  }

  Future<void> abandon() async {
    _timer?.cancel();
    final sid = state.sessionId;
    if (sid != null) {
      try {
        await apiPatch('/sessions/$sid', {'action': 'abandon'});
      } catch (_) {}
    }
    state = const TimerState();
  }

  Future<void> newPomodoro() async {
    await completeRest();
    state = const TimerState();
  }

  void _startCountdown(int seconds, VoidCallback onComplete) {
    _timer?.cancel();
    int remaining = seconds;
    _timer = Timer.periodic(const Duration(seconds: 1), (timer) {
      remaining--;
      if (remaining <= 0) {
        timer.cancel();
        onComplete();
      } else {
        state = state.copyWith(secondsLeft: remaining);
      }
    });
  }

  Future<void> _showNotification(String title, String body) async {
    const androidDetails = AndroidNotificationDetails(
      'pomodoro_channel',
      'Pomodoro Timer',
      channelDescription: 'Notifications for pomodoro timer',
      importance: Importance.high,
      priority: Priority.high,
    );
    const details = NotificationDetails(android: androidDetails);
    await _notifications.show(0, title, body, details);
  }

  @override
  void dispose() {
    _timer?.cancel();
    super.dispose();
  }
}

final timerProvider = StateNotifierProvider<TimerNotifier, TimerState>((ref) {
  return TimerNotifier();
});
