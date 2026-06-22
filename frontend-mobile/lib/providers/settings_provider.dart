import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../api_client.dart';

class SettingsState {
  final int workDurationSeconds;
  final int restDurationSeconds;
  final int? dailyGoal;
  final bool isLoading;
  final bool isSaving;
  final String? error;

  const SettingsState({
    this.workDurationSeconds = 1500,
    this.restDurationSeconds = 300,
    this.dailyGoal,
    this.isLoading = false,
    this.isSaving = false,
    this.error,
  });

  SettingsState copyWith({
    int? workDurationSeconds,
    int? restDurationSeconds,
    int? dailyGoal,
    bool? isLoading,
    bool? isSaving,
    String? error,
  }) {
    return SettingsState(
      workDurationSeconds: workDurationSeconds ?? this.workDurationSeconds,
      restDurationSeconds: restDurationSeconds ?? this.restDurationSeconds,
      dailyGoal: dailyGoal ?? this.dailyGoal,
      isLoading: isLoading ?? this.isLoading,
      isSaving: isSaving ?? this.isSaving,
      error: error ?? this.error,
    );
  }
}

class SettingsNotifier extends StateNotifier<SettingsState> {
  SettingsNotifier() : super(const SettingsState());

  Future<void> loadSettings() async {
    state = state.copyWith(isLoading: true, error: null);
    try {
      final data = await apiGet('/settings');
      state = SettingsState(
        workDurationSeconds: data['work_duration_seconds'] as int? ?? 1500,
        restDurationSeconds: data['rest_duration_seconds'] as int? ?? 300,
        dailyGoal: data['daily_goal'] as int?,
      );
    } catch (e) {
      state = SettingsState(error: e.toString());
    }
  }

  Future<bool> saveSettings({
    required int workDurationSeconds,
    required int restDurationSeconds,
    int? dailyGoal,
  }) async {
    state = state.copyWith(isSaving: true, error: null);
    try {
      final body = <String, dynamic>{
        'work_duration_seconds': workDurationSeconds,
        'rest_duration_seconds': restDurationSeconds,
      };
      if (dailyGoal != null) {
        body['daily_goal'] = dailyGoal;
      }
      await apiPatch('/settings', body);
      state = state.copyWith(
        workDurationSeconds: workDurationSeconds,
        restDurationSeconds: restDurationSeconds,
        dailyGoal: dailyGoal,
        isSaving: false,
      );
      return true;
    } catch (e) {
      state = state.copyWith(isSaving: false, error: e.toString());
      return false;
    }
  }
}

final settingsProvider =
    StateNotifierProvider<SettingsNotifier, SettingsState>((ref) {
  return SettingsNotifier();
});
