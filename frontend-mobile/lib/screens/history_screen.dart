import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../providers/session_provider.dart';

class HistoryScreen extends ConsumerStatefulWidget {
  const HistoryScreen({super.key});

  @override
  ConsumerState<HistoryScreen> createState() => _HistoryScreenState();
}

class _HistoryScreenState extends ConsumerState<HistoryScreen> {
  final _scrollController = ScrollController();

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) {
      ref.read(sessionListProvider.notifier).loadFirstPage();
    });
    _scrollController.addListener(_onScroll);
  }

  void _onScroll() {
    if (_scrollController.position.pixels >=
        _scrollController.position.maxScrollExtent - 200) {
      ref.read(sessionListProvider.notifier).loadNextPage();
    }
  }

  @override
  void dispose() {
    _scrollController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final state = ref.watch(sessionListProvider);
    final sessions = state.sessions;

    return RefreshIndicator(
      onRefresh: () => ref.read(sessionListProvider.notifier).refresh(),
      child: _buildContent(state, sessions),
    );
  }

  Widget _buildContent(SessionListState state, List<dynamic> sessions) {
    if (state.isLoading && sessions.isEmpty) {
      return const Center(child: CircularProgressIndicator());
    }

    if (state.error != null && sessions.isEmpty) {
      return Center(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(state.error!, style: const TextStyle(color: Colors.red)),
            const SizedBox(height: 8),
            TextButton(
              onPressed: () =>
                  ref.read(sessionListProvider.notifier).loadFirstPage(),
              child: const Text('Retry'),
            ),
          ],
        ),
      );
    }

    if (sessions.isEmpty) {
      return ListView(
        children: const [
          SizedBox(height: 200),
          Center(
            child: Text(
              'No sessions yet',
              style: TextStyle(fontSize: 16, color: Colors.grey),
            ),
          ),
        ],
      );
    }

    return ListView.builder(
      controller: _scrollController,
      itemCount: sessions.length + (state.isLoading ? 1 : 0),
      itemBuilder: (context, index) {
        if (index >= sessions.length) {
          return const Center(
            child: Padding(
              padding: EdgeInsets.all(16),
              child: CircularProgressIndicator(),
            ),
          );
        }
        return _SessionTile(session: sessions[index]);
      },
    );
  }
}

class _SessionTile extends StatelessWidget {
  final dynamic session;
  const _SessionTile({required this.session});

  @override
  Widget build(BuildContext context) {
    final topic = session['topic'] as String? ?? '';
    final status = session['status'] as String? ?? '';
    final startedAt = session['started_at'] as String?;
    final workDuration = session['work_duration_seconds'] as int? ?? 1500;
    final isCompleted = !['abandoned', 'in_progress'].contains(status);

    return Card(
      margin: const EdgeInsets.symmetric(horizontal: 12, vertical: 4),
      child: ListTile(
        leading: Icon(
          isCompleted ? Icons.check_circle : Icons.cancel,
          color: isCompleted ? Colors.green : Colors.red.shade300,
        ),
        title: Text(
          topic,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: const TextStyle(fontWeight: FontWeight.w500),
        ),
        subtitle: Text(
          '${formatDate(startedAt)}  ·  ${workDuration ~/ 60} min',
          style: const TextStyle(fontSize: 12, color: Colors.grey),
        ),
        trailing: Container(
          padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
          decoration: BoxDecoration(
            color: _statusColor(status).withValues(alpha: 0.1),
            borderRadius: BorderRadius.circular(12),
          ),
          child: Text(
            _statusLabel(status),
            style: TextStyle(
              fontSize: 11,
              color: _statusColor(status),
              fontWeight: FontWeight.w600,
            ),
          ),
        ),
      ),
    );
  }

  Color _statusColor(String status) {
    switch (status) {
      case 'rest_completed':
        return Colors.green;
      case 'work_completed':
      case 'resting':
        return Colors.blue;
      case 'abandoned':
        return Colors.red;
      default:
        return Colors.orange;
    }
  }

  String _statusLabel(String status) {
    switch (status) {
      case 'rest_completed':
        return 'Completed';
      case 'work_completed':
        return 'Work Done';
      case 'resting':
        return 'Resting';
      case 'abandoned':
        return 'Abandoned';
      default:
        return 'Active';
    }
  }
}
