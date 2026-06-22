import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../providers/calendar_provider.dart';

class CalendarScreen extends ConsumerStatefulWidget {
  const CalendarScreen({super.key});

  @override
  ConsumerState<CalendarScreen> createState() => _CalendarScreenState();
}

class _CalendarScreenState extends ConsumerState<CalendarScreen> {
  late DateTime _currentMonth;

  @override
  void initState() {
    super.initState();
    final now = DateTime.now();
    _currentMonth = DateTime(now.year, now.month);
    _loadMonth();
  }

  void _loadMonth() {
    ref
        .read(calendarProvider.notifier)
        .loadMonth(_currentMonth.year, _currentMonth.month);
  }

  void _previousMonth() {
    setState(() {
      _currentMonth = DateTime(_currentMonth.year, _currentMonth.month - 1);
    });
    _loadMonth();
  }

  void _nextMonth() {
    setState(() {
      _currentMonth = DateTime(_currentMonth.year, _currentMonth.month + 1);
    });
    _loadMonth();
  }

  @override
  Widget build(BuildContext context) {
    final state = ref.watch(calendarProvider);

    return Column(
      children: [
        // Month header
        _MonthHeader(
          month: _currentMonth,
          onPrevious: _previousMonth,
          onNext: _nextMonth,
        ),
        // Day-of-week labels
        const _WeekdayHeader(),
        // Calendar grid
        Expanded(
          child: state.isLoading
              ? const Center(child: CircularProgressIndicator())
              : state.error != null
                  ? Center(
                      child: Text(state.error!,
                          style: const TextStyle(color: Colors.red)))
                  : _MonthGrid(
                      month: _currentMonth,
                      days: state.days,
                    ),
        ),
      ],
    );
  }
}

class _MonthHeader extends StatelessWidget {
  final DateTime month;
  final VoidCallback onPrevious;
  final VoidCallback onNext;

  const _MonthHeader({
    required this.month,
    required this.onPrevious,
    required this.onNext,
  });

  @override
  Widget build(BuildContext context) {
    final months = [
      'January', 'February', 'March', 'April', 'May', 'June',
      'July', 'August', 'September', 'October', 'November', 'December'
    ];
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 12, horizontal: 16),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          IconButton(onPressed: onPrevious, icon: const Icon(Icons.chevron_left)),
          Text(
            '${months[month.month - 1]} ${month.year}',
            style: const TextStyle(fontSize: 18, fontWeight: FontWeight.w600),
          ),
          IconButton(onPressed: onNext, icon: const Icon(Icons.chevron_right)),
        ],
      ),
    );
  }
}

class _WeekdayHeader extends StatelessWidget {
  const _WeekdayHeader();

  @override
  Widget build(BuildContext context) {
    const days = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 8),
      child: Row(
        children: days.map((d) {
          return Expanded(
            child: Center(
              child: Text(
                d,
                style: const TextStyle(
                  fontSize: 12,
                  fontWeight: FontWeight.w600,
                  color: Colors.grey,
                ),
              ),
            ),
          );
        }).toList(),
      ),
    );
  }
}

class _MonthGrid extends StatelessWidget {
  final DateTime month;
  final List<dynamic> days;

  const _MonthGrid({required this.month, required this.days});

  @override
  Widget build(BuildContext context) {
    final firstDay = DateTime(month.year, month.month, 1);
    // Monday = 1, Sunday = 7
    final startOffset = (firstDay.weekday - 1);
    final daysInMonth = DateTime(month.year, month.month + 1, 0).day;

    final today = DateTime.now();
    final todayKey = '${today.year}-${today.month.toString().padLeft(2, '0')}-${today.day.toString().padLeft(2, '0')}';

    // Build a map from date string to day data
    final dayMap = <String, dynamic>{};
    for (final d in days) {
      dayMap[d['date'] as String] = d;
    }

    final cells = <Widget>[];

    // Empty cells for days before the 1st
    for (var i = 0; i < startOffset; i++) {
      cells.add(const _DayCell.empty());
    }

    for (var day = 1; day <= daysInMonth; day++) {
      final dateStr =
          '${month.year}-${month.month.toString().padLeft(2, '0')}-${day.toString().padLeft(2, '0')}';
      final dayData = dayMap[dateStr];
      final count = dayData?['count'] as int? ?? 0;
      final topics = (dayData?['topics'] as List<dynamic>?)
              ?.map((t) => t.toString())
              .toList() ??
          [];
      final isToday = dateStr == todayKey;

      cells.add(_DayCell(
        day: day,
        count: count,
        isToday: isToday,
        isCurrentMonth: true,
        topics: topics,
      ));
    }

    // Fill remaining cells to complete the grid
    while (cells.length % 7 != 0) {
      cells.add(const _DayCell.empty());
    }

    return Padding(
      padding: const EdgeInsets.all(8),
      child: GridView.count(
        crossAxisCount: 7,
        mainAxisSpacing: 4,
        crossAxisSpacing: 4,
        children: cells,
      ),
    );
  }
}

class _DayCell extends StatelessWidget {
  final int day;
  final int count;
  final bool isToday;
  final bool isCurrentMonth;
  final List<String> topics;

  const _DayCell({
    this.day = 0,
    this.count = 0,
    this.isToday = false,
    this.isCurrentMonth = true,
    this.topics = const [],
  });

  const _DayCell.empty()
      : day = 0,
        count = 0,
        isToday = false,
        isCurrentMonth = false,
        topics = const [];

  @override
  Widget build(BuildContext context) {
    if (day == 0) return const SizedBox.shrink();

    return GestureDetector(
      onTap: count > 0 && topics.isNotEmpty
          ? () => _showTopicsSheet(context)
          : null,
      child: Container(
        decoration: BoxDecoration(
          color: isToday ? Colors.blue.withValues(alpha: 0.1) : null,
          borderRadius: BorderRadius.circular(8),
          border: isToday
              ? Border.all(color: Colors.blue, width: 2)
              : null,
        ),
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Text(
              '$day',
              style: TextStyle(
                fontSize: 13,
                fontWeight: isToday ? FontWeight.bold : FontWeight.normal,
                color: isCurrentMonth ? Colors.black87 : Colors.grey,
              ),
            ),
            if (count > 0)
              Text(
                '$count',
                style: TextStyle(
                  fontSize: 11,
                  color: Colors.orange.shade700,
                  fontWeight: FontWeight.w600,
                ),
              ),
          ],
        ),
      ),
    );
  }

  void _showTopicsSheet(BuildContext context) {
    showModalBottomSheet(
      context: context,
      builder: (_) => Container(
        padding: const EdgeInsets.all(20),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              'Day $day — $count pomodoro${count > 1 ? 's' : ''}',
              style: const TextStyle(
                fontSize: 18,
                fontWeight: FontWeight.w600,
              ),
            ),
            const SizedBox(height: 12),
            ...topics.map((t) => Padding(
                  padding: const EdgeInsets.only(bottom: 8),
                  child: Row(
                    children: [
                      const Icon(Icons.circle, size: 8, color: Colors.orange),
                      const SizedBox(width: 8),
                      Text(t, style: const TextStyle(fontSize: 15)),
                    ],
                  ),
                )),
            const SizedBox(height: 16),
          ],
        ),
      ),
    );
  }
}
