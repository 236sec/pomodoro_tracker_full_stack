import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../api_client.dart';

class CalendarState {
  final List<dynamic> days;
  final bool isLoading;
  final String? error;

  const CalendarState({this.days = const [], this.isLoading = false, this.error});

  CalendarState copyWith({List<dynamic>? days, bool? isLoading, String? error}) {
    return CalendarState(
      days: days ?? this.days,
      isLoading: isLoading ?? this.isLoading,
      error: error ?? this.error,
    );
  }
}

class CalendarNotifier extends StateNotifier<CalendarState> {
  CalendarNotifier() : super(const CalendarState());

  Future<void> loadMonth(int year, int month) async {
    state = state.copyWith(isLoading: true, error: null);
    try {
      final data = await apiGet('/calendar?year=$year&month=$month');
      final days = (data['days'] as List<dynamic>?) ?? [];
      state = CalendarState(days: days);
    } catch (e) {
      state = CalendarState(error: e.toString());
    }
  }
}

final calendarProvider =
    StateNotifierProvider<CalendarNotifier, CalendarState>((ref) {
  return CalendarNotifier();
});
