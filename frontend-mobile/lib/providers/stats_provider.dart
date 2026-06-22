import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../api_client.dart';

class StatsState {
  final Map<String, dynamic>? stats;
  final Map<String, dynamic>? streak;
  final bool isLoading;
  final String? error;

  const StatsState({this.stats, this.streak, this.isLoading = false, this.error});

  StatsState copyWith({
    Map<String, dynamic>? stats,
    Map<String, dynamic>? streak,
    bool? isLoading,
    String? error,
  }) {
    return StatsState(
      stats: stats ?? this.stats,
      streak: streak ?? this.streak,
      isLoading: isLoading ?? this.isLoading,
      error: error ?? this.error,
    );
  }
}

class StatsNotifier extends StateNotifier<StatsState> {
  StatsNotifier() : super(const StatsState());

  Future<void> loadStats() async {
    state = state.copyWith(isLoading: true, error: null);
    try {
      final results = await Future.wait([
        apiGet('/stats'),
        apiGet('/stats/streak'),
      ]);
      state = StatsState(
        stats: results[0] as Map<String, dynamic>?,
        streak: results[1] as Map<String, dynamic>?,
      );
    } catch (e) {
      state = StatsState(error: e.toString());
    }
  }
}

final statsProvider =
    StateNotifierProvider<StatsNotifier, StatsState>((ref) {
  return StatsNotifier();
});
