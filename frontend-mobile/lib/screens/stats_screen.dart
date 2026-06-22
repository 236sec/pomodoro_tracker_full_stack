import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../providers/stats_provider.dart';

class StatsScreen extends ConsumerStatefulWidget {
  const StatsScreen({super.key});

  @override
  ConsumerState<StatsScreen> createState() => _StatsScreenState();
}

class _StatsScreenState extends ConsumerState<StatsScreen> {
  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) {
      ref.read(statsProvider.notifier).loadStats();
    });
  }

  @override
  Widget build(BuildContext context) {
    final state = ref.watch(statsProvider);

    if (state.isLoading) {
      return const Center(child: CircularProgressIndicator());
    }

    if (state.error != null) {
      return Center(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(state.error!, style: const TextStyle(color: Colors.red)),
            const SizedBox(height: 8),
            TextButton(
              onPressed: () => ref.read(statsProvider.notifier).loadStats(),
              child: const Text('Retry'),
            ),
          ],
        ),
      );
    }

    if (state.stats == null) {
      return const Center(child: Text('No data yet'));
    }

    final stats = state.stats!;
    final streak = state.streak;

    return SingleChildScrollView(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Streak card
          if (streak != null) _StreakCard(streak: streak),
          const SizedBox(height: 16),

          // Summary cards
          _SummaryCards(stats: stats),
          const SizedBox(height: 24),

          // Weekly chart
          const Text(
            'This Week',
            style: TextStyle(fontSize: 18, fontWeight: FontWeight.w600),
          ),
          const SizedBox(height: 12),
          _WeeklyChart(weekly: stats['weekly'] as List<dynamic>? ?? []),
          const SizedBox(height: 24),

          // Topic breakdown
          const Text(
            'Topic Breakdown',
            style: TextStyle(fontSize: 18, fontWeight: FontWeight.w600),
          ),
          const SizedBox(height: 12),
          _TopicBreakdown(
            breakdown: stats['topic_breakdown'] as List<dynamic>? ?? [],
          ),
        ],
      ),
    );
  }
}

class _StreakCard extends StatelessWidget {
  final Map<String, dynamic> streak;
  const _StreakCard({required this.streak});

  @override
  Widget build(BuildContext context) {
    final current = streak['current'] as int? ?? 0;
    final longest = streak['longest'] as int? ?? 0;

    return Card(
      color: Colors.orange.withValues(alpha: 0.08),
      child: Padding(
        padding: const EdgeInsets.all(20),
        child: Row(
          mainAxisAlignment: MainAxisAlignment.spaceAround,
          children: [
            Column(
              children: [
                Text(
                  '$current',
                  style: const TextStyle(
                    fontSize: 36,
                    fontWeight: FontWeight.bold,
                    color: Colors.orange,
                  ),
                ),
                const Text('Current Streak',
                    style: TextStyle(color: Colors.grey)),
              ],
            ),
            Container(width: 1, height: 50, color: Colors.orange.shade200),
            Column(
              children: [
                Text(
                  '$longest',
                  style: const TextStyle(
                    fontSize: 36,
                    fontWeight: FontWeight.bold,
                    color: Colors.deepOrange,
                  ),
                ),
                const Text('Longest Streak',
                    style: TextStyle(color: Colors.grey)),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

class _SummaryCards extends StatelessWidget {
  final Map<String, dynamic> stats;
  const _SummaryCards({required this.stats});

  @override
  Widget build(BuildContext context) {
    final totalSessions = stats['total_sessions'] as int? ?? 0;
    final totalHours = (stats['total_hours'] as num? ?? 0).toStringAsFixed(1);
    final avgPerDay = (stats['avg_per_day'] as num? ?? 0).toStringAsFixed(1);

    return Row(
      children: [
        Expanded(
          child: _SummaryCard(label: 'Sessions', value: '$totalSessions'),
        ),
        const SizedBox(width: 8),
        Expanded(
          child: _SummaryCard(label: 'Hours', value: totalHours),
        ),
        const SizedBox(width: 8),
        Expanded(
          child: _SummaryCard(label: 'Avg/Day', value: avgPerDay),
        ),
      ],
    );
  }
}

class _SummaryCard extends StatelessWidget {
  final String label;
  final String value;
  const _SummaryCard({required this.label, required this.value});

  @override
  Widget build(BuildContext context) {
    return Card(
      child: Padding(
        padding: const EdgeInsets.symmetric(vertical: 16, horizontal: 8),
        child: Column(
          children: [
            Text(
              value,
              style: const TextStyle(
                fontSize: 24,
                fontWeight: FontWeight.bold,
              ),
            ),
            const SizedBox(height: 4),
            Text(label, style: const TextStyle(fontSize: 12, color: Colors.grey)),
          ],
        ),
      ),
    );
  }
}

class _WeeklyChart extends StatelessWidget {
  final List<dynamic> weekly;
  const _WeeklyChart({required this.weekly});

  @override
  Widget build(BuildContext context) {
    if (weekly.isEmpty) {
      return const Text('No data this week', style: TextStyle(color: Colors.grey));
    }

    final maxCount = weekly
        .map((d) => d['count'] as int? ?? 0)
        .fold<int>(0, (a, b) => a > b ? a : b);

    return SizedBox(
      height: 160,
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.end,
        children: weekly.map((day) {
          final count = day['count'] as int? ?? 0;
          final dateStr = day['date'] as String? ?? '';
          final dayLabel = dateStr.length >= 10
              ? dateStr.substring(8, 10)
              : '';
          final height = maxCount > 0
              ? (count / maxCount * 120).clamp(4.0, 120.0)
              : 4.0;

          return Expanded(
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 2),
              child: Column(
                mainAxisAlignment: MainAxisAlignment.end,
                children: [
                  Text('$count',
                      style: const TextStyle(fontSize: 11, fontWeight: FontWeight.w600)),
                  const SizedBox(height: 4),
                  Container(
                    height: height,
                    decoration: BoxDecoration(
                      color: count > 0 ? Colors.blue : Colors.grey.shade200,
                      borderRadius: const BorderRadius.vertical(
                        top: Radius.circular(4),
                      ),
                    ),
                  ),
                  const SizedBox(height: 4),
                  Text(dayLabel,
                      style: const TextStyle(fontSize: 10, color: Colors.grey)),
                ],
              ),
            ),
          );
        }).toList(),
      ),
    );
  }
}

class _TopicBreakdown extends StatelessWidget {
  final List<dynamic> breakdown;
  const _TopicBreakdown({required this.breakdown});

  @override
  Widget build(BuildContext context) {
    if (breakdown.isEmpty) {
      return const Text('No topics yet', style: TextStyle(color: Colors.grey));
    }

    return Column(
      children: breakdown.map((topic) {
        final name = topic['topic'] as String? ?? '';
        final hours = (topic['hours'] as num? ?? 0).toStringAsFixed(1);
        final sessions = topic['sessions'] as int? ?? 0;

        return Padding(
          padding: const EdgeInsets.only(bottom: 12),
          child: Row(
            children: [
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(name,
                        style: const TextStyle(
                            fontWeight: FontWeight.w500, fontSize: 15)),
                    Text(
                      '$sessions sessions',
                      style: const TextStyle(fontSize: 12, color: Colors.grey),
                    ),
                  ],
                ),
              ),
              Text(
                '${hours}h',
                style: const TextStyle(
                  fontWeight: FontWeight.w600,
                  fontSize: 16,
                ),
              ),
            ],
          ),
        );
      }).toList(),
    );
  }
}
