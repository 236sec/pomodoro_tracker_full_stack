import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../api_client.dart';

class SessionListState {
  final List<dynamic> sessions;
  final bool isLoading;
  final bool hasMore;
  final int currentPage;
  final String? error;

  const SessionListState({
    this.sessions = const [],
    this.isLoading = false,
    this.hasMore = true,
    this.currentPage = 1,
    this.error,
  });

  SessionListState copyWith({
    List<dynamic>? sessions,
    bool? isLoading,
    bool? hasMore,
    int? currentPage,
    String? error,
  }) {
    return SessionListState(
      sessions: sessions ?? this.sessions,
      isLoading: isLoading ?? this.isLoading,
      hasMore: hasMore ?? this.hasMore,
      currentPage: currentPage ?? this.currentPage,
      error: error ?? this.error,
    );
  }
}

class SessionNotifier extends StateNotifier<SessionListState> {
  SessionNotifier() : super(const SessionListState());

  Future<void> loadFirstPage() async {
    state = state.copyWith(isLoading: true, error: null);
    try {
      final data = await apiGet('/sessions?page=1&per_page=20');
      final sessions = data['sessions'] as List<dynamic>? ?? [];
      final totalCount = data['total'] as int? ?? 0;
      state = SessionListState(
        sessions: sessions,
        isLoading: false,
        hasMore: sessions.length < totalCount,
        currentPage: 1,
      );
    } catch (e) {
      state = SessionListState(error: e.toString());
    }
  }

  Future<void> loadNextPage() async {
    if (state.isLoading || !state.hasMore) return;
    final nextPage = state.currentPage + 1;
    state = state.copyWith(isLoading: true);
    try {
      final data = await apiGet('/sessions?page=$nextPage&per_page=20');
      final newSessions = data['sessions'] as List<dynamic>? ?? [];
      final totalCount = data['total'] as int? ?? 0;
      state = state.copyWith(
        sessions: [...state.sessions, ...newSessions],
        isLoading: false,
        currentPage: nextPage,
        hasMore: (state.sessions.length + newSessions.length) < totalCount,
        error: null,
      );
    } catch (e) {
      state = state.copyWith(isLoading: false, error: e.toString());
    }
  }

  Future<void> refresh() => loadFirstPage();
}

final sessionListProvider =
    StateNotifierProvider<SessionNotifier, SessionListState>((ref) {
  return SessionNotifier();
});

// Topics for autocomplete
class TopicsState {
  final List<String> topics;
  final bool isLoading;
  final String? error;

  const TopicsState({this.topics = const [], this.isLoading = false, this.error});

  TopicsState copyWith({List<String>? topics, bool? isLoading, String? error}) {
    return TopicsState(
      topics: topics ?? this.topics,
      isLoading: isLoading ?? this.isLoading,
      error: error ?? this.error,
    );
  }
}

class TopicsNotifier extends StateNotifier<TopicsState> {
  TopicsNotifier() : super(const TopicsState());

  Future<void> loadTopics() async {
    if (state.topics.isNotEmpty) return; // already loaded
    state = state.copyWith(isLoading: true);
    try {
      final data = await apiGet('/topics');
      final topics = (data['topics'] as List<dynamic>? ?? [])
          .map((t) => t.toString())
          .toList();
      state = TopicsState(topics: topics);
    } catch (e) {
      state = TopicsState(error: e.toString());
    }
  }
}

final topicsProvider =
    StateNotifierProvider<TopicsNotifier, TopicsState>((ref) {
  return TopicsNotifier();
});

// Helper to format date
String formatDate(String? dateStr) {
  if (dateStr == null) return '';
  try {
    final dt = DateTime.parse(dateStr);
    final months = [
      'Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun',
      'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'
    ];
    return '${months[dt.month - 1]} ${dt.day}, ${dt.year} ${dt.hour.toString().padLeft(2, '0')}:${dt.minute.toString().padLeft(2, '0')}';
  } catch (_) {
    return dateStr;
  }
}
