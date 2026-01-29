import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../models/app_state.dart';
import '../bridge/native.dart';
import '../widgets/vault_selector.dart';
import '../widgets/password_dialog.dart';
import 'entry_list_screen.dart';

class HomeScreen extends StatelessWidget {
  const HomeScreen({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('VoidPad'),
        actions: [
          Consumer<AppState>(
            builder: (context, state, _) {
              if (state.isUnlocked) {
                return IconButton(
                  icon: const Icon(Icons.lock),
                  tooltip: 'Lock Vault',
                  onPressed: () => _lockVault(context),
                );
              }
              return const SizedBox.shrink();
            },
          ),
        ],
      ),
      body: Consumer<AppState>(
        builder: (context, state, _) {
          if (state.isLoading) {
            return const Center(child: CircularProgressIndicator());
          }

          if (state.error != null) {
            return Center(
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  Icon(Icons.error_outline, size: 64, color: Colors.red[300]),
                  const SizedBox(height: 16),
                  Text(
                    state.error!,
                    style: const TextStyle(fontSize: 16),
                    textAlign: TextAlign.center,
                  ),
                  const SizedBox(height: 24),
                  ElevatedButton(
                    onPressed: () => state.clearError(),
                    child: const Text('Dismiss'),
                  ),
                ],
              ),
            );
          }

          if (!state.hasVault) {
            return const VaultSelector();
          }

          if (state.isLocked) {
            return Center(
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  const Icon(
                    Icons.lock_outline,
                    size: 80,
                    color: Colors.deepPurple,
                  ),
                  const SizedBox(height: 24),
                  const Text('Vault is locked', style: TextStyle(fontSize: 20)),
                  const SizedBox(height: 32),
                  ElevatedButton.icon(
                    onPressed: () => _unlockVault(context),
                    icon: const Icon(Icons.lock_open),
                    label: const Text('Unlock'),
                  ),
                ],
              ),
            );
          }

          // Unlocked state - show entries
          return Center(
            child: Column(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                const Icon(
                  Icons.check_circle_outline,
                  size: 80,
                  color: Colors.green,
                ),
                const SizedBox(height: 24),
                const Text('Vault is unlocked', style: TextStyle(fontSize: 20)),
                const SizedBox(height: 8),
                Text(
                  '${state.entryCount} entries',
                  style: const TextStyle(fontSize: 16, color: Colors.grey),
                ),
                const SizedBox(height: 32),
                ElevatedButton.icon(
                  onPressed: () {
                    Navigator.push(
                      context,
                      MaterialPageRoute(
                        builder: (context) => const EntryListScreen(),
                      ),
                    );
                  },
                  icon: const Icon(Icons.folder_open),
                  label: const Text('View Entries'),
                ),
              ],
            ),
          );
        },
      ),
    );
  }

  Future<void> _unlockVault(BuildContext context) async {
    final password = await showDialog<String>(
      context: context,
      builder: (_) => const PasswordDialog(title: 'Unlock Vault'),
    );

    if (password != null && context.mounted) {
      final state = Provider.of<AppState>(context, listen: false);
      state.setLoading(true);

      try {
        final native = VoidPadNative.instance;
        final response = native.openVault(state.vaultPath!, password);

        if (response.success) {
          final sessionState = native.getSessionState();
          if (sessionState.success && sessionState.data != null) {
            state.updateSession(
              state: SessionState.unlocked,
              vaultPath: sessionState.data!.vaultPath,
              entryCount: sessionState.data!.entryCount,
            );
          }
        } else {
          state.setError(response.error ?? 'Failed to unlock vault');
        }
      } catch (e) {
        state.setError('Error: $e');
      } finally {
        state.setLoading(false);
      }
    }
  }

  Future<void> _lockVault(BuildContext context) async {
    final state = Provider.of<AppState>(context, listen: false);

    try {
      final native = VoidPadNative.instance;
      final response = native.lockVault();

      if (response.success) {
        state.updateSession(
          state: SessionState.locked,
          vaultPath: state.vaultPath,
        );
      } else {
        state.setError(response.error ?? 'Failed to lock vault');
      }
    } catch (e) {
      state.setError('Error: $e');
    }
  }
}
