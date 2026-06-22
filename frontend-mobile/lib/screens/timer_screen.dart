import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../api_client.dart';
import '../providers/timer_provider.dart';
import '../providers/session_provider.dart';

class TimerScreen extends ConsumerStatefulWidget {
  const TimerScreen({super.key});

  @override
  ConsumerState<TimerScreen> createState() => _TimerScreenState();
}

class _TimerScreenState extends ConsumerState<TimerScreen> {
  final _topicController = TextEditingController();
  final _focusNode = FocusNode();
  List<String> _filteredTopics = [];
  bool _showDropdown = false;

  @override
  void initState() {
    super.initState();
    _focusNode.addListener(() {
      if (_focusNode.hasFocus) {
        _loadTopics();
        setState(() => _showDropdown = true);
      } else {
        // Delay hiding so tap on suggestion registers
        Future.delayed(const Duration(milliseconds: 200), () {
          if (mounted) setState(() => _showDropdown = false);
        });
      }
    });
  }

  @override
  void dispose() {
    _topicController.dispose();
    _focusNode.dispose();
    super.dispose();
  }

  Future<void> _loadTopics() async {
    try {
      final data = await apiGet('/topics');
      final topics = (data as List<dynamic>? ?? [])
          .map((t) => t.toString())
          .toList();
      if (mounted) {
        setState(() => _filteredTopics = topics);
      }
    } catch (_) {}
  }

  void _onTopicChanged(String value) {
    final topics = ref.read(topicsProvider).topics;
    if (topics.isEmpty) {
      _loadTopics();
    }
    setState(() {
      _filteredTopics = topics
          .where((t) => t.toLowerCase().contains(value.toLowerCase()))
          .toList();
      _showDropdown = value.isNotEmpty && _filteredTopics.isNotEmpty;
    });
    ref.read(timerProvider.notifier).setTopic(value);
  }

  @override
  Widget build(BuildContext context) {
    final timer = ref.watch(timerProvider);
    final notifier = ref.read(timerProvider.notifier);

    return SingleChildScrollView(
      padding: const EdgeInsets.all(24),
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          // Daily goal display
          const _DailyGoalWidget(),
          const SizedBox(height: 24),

          // Topic input (idle and rest_complete)
          if (timer.phase == TimerPhase.idle ||
              timer.phase == TimerPhase.restComplete) ...[
            // Autocomplete via overlay
            TextField(
              controller: _topicController,
              focusNode: _focusNode,
              decoration: const InputDecoration(
                labelText: 'What are you learning?',
                hintText: 'e.g. Rust async, React hooks...',
                border: OutlineInputBorder(),
              ),
              onChanged: _onTopicChanged,
              textInputAction: TextInputAction.done,
              onSubmitted: (_) {
                if (_topicController.text.trim().isNotEmpty) notifier.start();
              },
            ),
            if (_showDropdown && _filteredTopics.isNotEmpty)
              Container(
                margin: const EdgeInsets.only(top: 4),
                decoration: BoxDecoration(
                  border: Border.all(color: Colors.grey.shade300),
                  borderRadius: BorderRadius.circular(8),
                  color: Colors.white,
                ),
                constraints: const BoxConstraints(maxHeight: 180),
                child: ListView(
                  shrinkWrap: true,
                  children: _filteredTopics.map((topic) {
                    return ListTile(
                      dense: true,
                      title: Text(topic, style: const TextStyle(fontSize: 14)),
                      onTap: () {
                        _topicController.text = topic;
                        notifier.setTopic(topic);
                        setState(() => _showDropdown = false);
                        _focusNode.unfocus();
                      },
                    );
                  }).toList(),
                ),
              ),
            const SizedBox(height: 24),
          ],

          // Timer display
          if (timer.phase == TimerPhase.focusing ||
              timer.phase == TimerPhase.resting) ...[
            Text(
              timer.phase == TimerPhase.focusing ? 'Focus' : 'Rest',
              style: const TextStyle(
                fontSize: 14,
                fontWeight: FontWeight.w600,
                color: Color(0xFF6B7280),
                letterSpacing: 2,
              ),
            ),
            const SizedBox(height: 4),
            Text(
              timer.topic,
              style: const TextStyle(
                fontSize: 16,
                color: Color(0xFF9CA3AF),
              ),
            ),
            const SizedBox(height: 16),
            Text(
              _formatTime(timer.secondsLeft),
              style: const TextStyle(
                fontSize: 72,
                fontWeight: FontWeight.bold,
                fontFamily: 'monospace',
                color: Color(0xFF1F2937),
              ),
            ),
          ],

          // Work complete
          if (timer.phase == TimerPhase.workComplete) ...[
            const Text(
              'Work complete!',
              style: TextStyle(
                fontSize: 24,
                fontWeight: FontWeight.w600,
                color: Color(0xFF059669),
              ),
            ),
            const SizedBox(height: 8),
            Text(
              'Topic: ${timer.topic}',
              style: const TextStyle(color: Color(0xFF6B7280)),
            ),
          ],

          // Rest complete
          if (timer.phase == TimerPhase.restComplete) ...[
            const Text(
              'Rest complete!',
              style: TextStyle(
                fontSize: 24,
                fontWeight: FontWeight.w600,
                color: Color(0xFF2563EB),
              ),
            ),
            const SizedBox(height: 8),
            const Text(
              'Ready for another pomodoro?',
              style: TextStyle(color: Color(0xFF6B7280)),
            ),
          ],

          const SizedBox(height: 24),

          // Action buttons
          if (timer.phase == TimerPhase.idle)
            ElevatedButton(
              onPressed:
                  _topicController.text.trim().isEmpty ? null : notifier.start,
              style: ElevatedButton.styleFrom(
                backgroundColor: const Color(0xFF2563EB),
                foregroundColor: Colors.white,
                padding: const EdgeInsets.symmetric(
                  horizontal: 32,
                  vertical: 14,
                ),
                shape: RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(8),
                ),
              ),
              child: const Text(
                'Start Pomodoro',
                style: TextStyle(fontSize: 16, fontWeight: FontWeight.w600),
              ),
            ),

          if (timer.phase == TimerPhase.workComplete)
            ElevatedButton(
              onPressed: notifier.startRest,
              style: ElevatedButton.styleFrom(
                backgroundColor: const Color(0xFF059669),
                foregroundColor: Colors.white,
                padding: const EdgeInsets.symmetric(
                  horizontal: 32,
                  vertical: 14,
                ),
                shape: RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(8),
                ),
              ),
              child: const Text(
                'Start Rest (5:00)',
                style: TextStyle(fontSize: 16, fontWeight: FontWeight.w600),
              ),
            ),

          if (timer.phase == TimerPhase.restComplete)
            ElevatedButton(
              onPressed: () {
                _topicController.clear();
                notifier.newPomodoro();
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: const Color(0xFF2563EB),
                foregroundColor: Colors.white,
                padding: const EdgeInsets.symmetric(
                  horizontal: 32,
                  vertical: 14,
                ),
                shape: RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(8),
                ),
              ),
              child: const Text(
                'New Pomodoro',
                style: TextStyle(fontSize: 16, fontWeight: FontWeight.w600),
              ),
            ),

          const SizedBox(height: 12),

          // Abandon button
          if (timer.phase == TimerPhase.focusing ||
              timer.phase == TimerPhase.resting ||
              timer.phase == TimerPhase.workComplete)
            TextButton(
              onPressed: () {
                _topicController.clear();
                notifier.abandon();
              },
              child: const Text(
                'Abandon',
                style: TextStyle(color: Color(0xFFDC2626)),
              ),
            ),

          // Error
          if (timer.error != null) ...[
            const SizedBox(height: 12),
            Container(
              padding: const EdgeInsets.all(12),
              decoration: BoxDecoration(
                color: const Color(0xFFFEE2E2),
                borderRadius: BorderRadius.circular(8),
              ),
              child: Text(
                timer.error!,
                style: const TextStyle(color: Color(0xFFDC2626)),
                textAlign: TextAlign.center,
              ),
            ),
          ],
        ],
      ),
    );
  }

  String _formatTime(int seconds) {
    final m = (seconds ~/ 60).toString().padLeft(2, '0');
    final s = (seconds % 60).toString().padLeft(2, '0');
    return '$m:$s';
  }
}

/// Shows today's completed count vs daily goal
class _DailyGoalWidget extends ConsumerStatefulWidget {
  const _DailyGoalWidget();

  @override
  ConsumerState<_DailyGoalWidget> createState() => _DailyGoalWidgetState();
}

class _DailyGoalWidgetState extends ConsumerState<_DailyGoalWidget> {
  int _todayCount = 0;
  int? _dailyGoal;
  bool _loaded = false;

  @override
  void initState() {
    super.initState();
    _loadDailyProgress();
  }

  Future<void> _loadDailyProgress() async {
    try {
      final now = DateTime.now();
      final data = await apiGet(
          '/calendar?year=${now.year}&month=${now.month}');
      final days = data as List<dynamic>? ?? [];
      final todayStr =
          '${now.year}-${now.month.toString().padLeft(2, '0')}-${now.day.toString().padLeft(2, '0')}';

      final today = days.firstWhere(
        (d) => d['date'] == todayStr,
        orElse: () => null,
      );
      final count = today?['count'] as int? ?? 0;

      final settings = await apiGet('/settings');
      final goal = settings['daily_goal'] as int?;

      if (mounted) {
        setState(() {
          _todayCount = count;
          _dailyGoal = goal;
          _loaded = true;
        });
      }
    } catch (_) {
      if (mounted) setState(() => _loaded = true);
    }
  }

  @override
  Widget build(BuildContext context) {
    if (!_loaded) return const SizedBox.shrink();
    if (_dailyGoal == null) return const SizedBox.shrink();

    final progress = _dailyGoal! > 0 ? _todayCount / _dailyGoal! : 0.0;

    return Container(
      padding: const EdgeInsets.all(16),
      decoration: BoxDecoration(
        color: Colors.blue.withValues(alpha: 0.05),
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: Colors.blue.withValues(alpha: 0.2)),
      ),
      child: Column(
        children: [
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              const Text(
                "Today's Goal",
                style: TextStyle(fontWeight: FontWeight.w600),
              ),
              Text(
                '$_todayCount / $_dailyGoal',
                style: const TextStyle(
                  fontWeight: FontWeight.bold,
                  fontSize: 16,
                ),
              ),
            ],
          ),
          const SizedBox(height: 8),
          ClipRRect(
            borderRadius: BorderRadius.circular(4),
            child: LinearProgressIndicator(
              value: progress.clamp(0.0, 1.0),
              minHeight: 8,
              backgroundColor: Colors.grey.shade200,
              valueColor:
                  const AlwaysStoppedAnimation<Color>(Color(0xFF2563EB)),
            ),
          ),
        ],
      ),
    );
  }
}
