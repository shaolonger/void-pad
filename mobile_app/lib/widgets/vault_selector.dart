import 'package:flutter/material.dart';
import 'package:flutter/foundation.dart';
import 'package:provider/provider.dart';
import 'package:file_picker/file_picker.dart';
import '../models/app_state.dart';
import '../bridge/native.dart';
import 'password_dialog.dart';

class VaultSelector extends StatelessWidget {
  const VaultSelector({super.key});

  @override
  Widget build(BuildContext context) {
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(24.0),
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Icon(Icons.security, size: 100, color: Colors.deepPurple[300]),
            const SizedBox(height: 32),
            const Text(
              'Welcome to VoidPad',
              style: TextStyle(fontSize: 28, fontWeight: FontWeight.bold),
            ),
            const SizedBox(height: 16),
            const Text(
              'Secure notebook with zero-knowledge encryption',
              style: TextStyle(fontSize: 16, color: Colors.grey),
              textAlign: TextAlign.center,
            ),
            const SizedBox(height: 48),
            SizedBox(
              width: double.infinity,
              child: ElevatedButton.icon(
                onPressed: () => _createVault(context),
                icon: const Icon(Icons.add),
                label: const Text('Create New Vault'),
                style: ElevatedButton.styleFrom(
                  padding: const EdgeInsets.all(16),
                  textStyle: const TextStyle(fontSize: 16),
                ),
              ),
            ),
            const SizedBox(height: 16),
            SizedBox(
              width: double.infinity,
              child: OutlinedButton.icon(
                onPressed: () => _openVault(context),
                icon: const Icon(Icons.folder_open),
                label: const Text('Open Existing Vault'),
                style: OutlinedButton.styleFrom(
                  padding: const EdgeInsets.all(16),
                  textStyle: const TextStyle(fontSize: 16),
                ),
              ),
            ),
            const SizedBox(height: 48),
            Container(
              padding: const EdgeInsets.all(16),
              decoration: BoxDecoration(
                color: Colors.orange[900]?.withValues(alpha: 0.2),
                border: Border.all(color: Colors.orange),
                borderRadius: BorderRadius.circular(8),
              ),
              child: Row(
                children: [
                  const Icon(Icons.warning_amber, color: Colors.orange),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Text(
                      'Mobile apps have reduced memory protection. See Settings for details.',
                      style: TextStyle(color: Colors.orange[200], fontSize: 12),
                    ),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }

  Future<void> _createVault(BuildContext context) async {
    final password = await showDialog<String>(
      context: context,
      builder: (_) =>
          const PasswordDialog(title: 'Create Vault', isCreating: true),
    );

    if (password != null && context.mounted) {
      // On Android, use FileType.any since custom extensions aren't well supported
      final result = await FilePicker.platform.saveFile(
        dialogTitle: 'Save Vault',
        fileName: 'my_vault.vpad',
        bytes: Uint8List(
          0,
        ), // Provide empty byte array to satisfy Android requirement
      );

      if (result != null && context.mounted) {
        final state = Provider.of<AppState>(context, listen: false);
        state.setLoading(true);

        try {
          final native = VoidPadNative.instance;
          print('[DEBUG] Creating vault: $result');
          final response = native.createVault(result, password);
          print(
            '[DEBUG] Create vault response: success=${response.success}, error=${response.error}',
          );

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
            state.setError(response.error ?? 'Failed to create vault');
          }
        } catch (e) {
          state.setError('Error: $e');
        } finally {
          state.setLoading(false);
        }
      }
    }
  }

  Future<void> _openVault(BuildContext context) async {
    final result = await FilePicker.platform.pickFiles(type: FileType.any);

    if (result != null && result.files.single.path != null && context.mounted) {
      final vaultPath = result.files.single.path!;

      final password = await showDialog<String>(
        context: context,
        builder: (_) => const PasswordDialog(title: 'Open Vault'),
      );

      if (password != null && context.mounted) {
        final state = Provider.of<AppState>(context, listen: false);
        state.setLoading(true);

        try {
          final native = VoidPadNative.instance;
          print('[DEBUG] Opening vault: $vaultPath');
          final response = native.openVault(vaultPath, password);
          print(
            '[DEBUG] Open vault response: success=${response.success}, error=${response.error}',
          );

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
            state.setError(response.error ?? 'Failed to open vault');
          }
        } catch (e) {
          state.setError('Error: $e');
        } finally {
          state.setLoading(false);
        }
      }
    }
  }
}
