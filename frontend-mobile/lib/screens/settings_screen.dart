import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../providers/settings_provider.dart';

class SettingsScreen extends ConsumerStatefulWidget {
  const SettingsScreen({super.key});

  @override
  ConsumerState<SettingsScreen> createState() => _SettingsScreenState();
}

class _SettingsScreenState extends ConsumerState<SettingsScreen> {
  final _workController = TextEditingController();
  final _restController = TextEditingController();
  final _goalController = TextEditingController();

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) {
      ref.read(settingsProvider.notifier).loadSettings();
    });
  }

  @override
  void dispose() {
    _workController.dispose();
    _restController.dispose();
    _goalController.dispose();
    super.dispose();
  }

  void _populateControllers(SettingsState settings) {
    _workController.text = (settings.workDurationSeconds ~/ 60).toString();
    _restController.text = (settings.restDurationSeconds ~/ 60).toString();
    _goalController.text = settings.dailyGoal?.toString() ?? '';
  }

  @override
  Widget build(BuildContext context) {
    final settings = ref.watch(settingsProvider);

    // Populate controllers when settings load
    ref.listen<SettingsState>(settingsProvider, (prev, next) {
      if (prev == null || prev.isLoading) {
        _populateControllers(next);
      }
    });

    if (settings.isLoading) {
      return const Center(child: CircularProgressIndicator());
    }

    if (settings.error != null &&
        settings.workDurationSeconds == 1500 &&
        settings.restDurationSeconds == 300) {
      return Center(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(settings.error!, style: const TextStyle(color: Colors.red)),
            const SizedBox(height: 8),
            TextButton(
              onPressed: () =>
                  ref.read(settingsProvider.notifier).loadSettings(),
              child: const Text('Retry'),
            ),
          ],
        ),
      );
    }

    return SingleChildScrollView(
      padding: const EdgeInsets.all(24),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          const Text(
            'Timer Settings',
            style: TextStyle(fontSize: 20, fontWeight: FontWeight.bold),
          ),
          const SizedBox(height: 24),

          // Work duration
          TextField(
            controller: _workController,
            keyboardType: TextInputType.number,
            decoration: const InputDecoration(
              labelText: 'Work duration (minutes)',
              border: OutlineInputBorder(),
              suffixText: 'min',
            ),
          ),
          const SizedBox(height: 16),

          // Rest duration
          TextField(
            controller: _restController,
            keyboardType: TextInputType.number,
            decoration: const InputDecoration(
              labelText: 'Rest duration (minutes)',
              border: OutlineInputBorder(),
              suffixText: 'min',
            ),
          ),
          const SizedBox(height: 24),

          const Text(
            'Daily Goal',
            style: TextStyle(fontSize: 20, fontWeight: FontWeight.bold),
          ),
          const SizedBox(height: 12),

          // Daily goal
          TextField(
            controller: _goalController,
            keyboardType: TextInputType.number,
            decoration: const InputDecoration(
              labelText: 'Pomodoros per day',
              border: OutlineInputBorder(),
              hintText: 'e.g. 8',
            ),
          ),
          const SizedBox(height: 32),

          // Save button
          SizedBox(
            width: double.infinity,
            child: ElevatedButton(
              onPressed: settings.isSaving
                  ? null
                  : () async {
                      final workMin = int.tryParse(_workController.text) ?? 0;
                      final restMin = int.tryParse(_restController.text) ?? 0;
                      final goal = int.tryParse(_goalController.text);

                      if (workMin <= 0 || restMin <= 0) {
                        ScaffoldMessenger.of(context).showSnackBar(
                          const SnackBar(
                            content: Text('Durations must be greater than 0'),
                          ),
                        );
                        return;
                      }

                      final success = await ref
                          .read(settingsProvider.notifier)
                          .saveSettings(
                            workDurationSeconds: workMin * 60,
                            restDurationSeconds: restMin * 60,
                            dailyGoal: goal,
                          );

                      if (mounted && context.mounted) {
                        ScaffoldMessenger.of(context).showSnackBar(
                          SnackBar(
                            content: Text(success
                                ? 'Settings saved'
                                : 'Failed to save settings'),
                            backgroundColor:
                                success ? Colors.green : Colors.red,
                          ),
                        );
                      }
                    },
              style: ElevatedButton.styleFrom(
                backgroundColor: const Color(0xFF2563EB),
                foregroundColor: Colors.white,
                padding: const EdgeInsets.symmetric(vertical: 16),
                shape: RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(8),
                ),
              ),
              child: settings.isSaving
                  ? const SizedBox(
                      height: 20,
                      width: 20,
                      child: CircularProgressIndicator(
                        strokeWidth: 2,
                        color: Colors.white,
                      ),
                    )
                  : const Text(
                      'Save Settings',
                      style:
                          TextStyle(fontSize: 16, fontWeight: FontWeight.w600),
                    ),
            ),
          ),
        ],
      ),
    );
  }
}
