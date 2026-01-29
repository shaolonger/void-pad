<script>
  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { open, save } from '@tauri-apps/plugin-dialog';

  let sessionState = 'Loading...';
  let vaultPath = '';
  let error = '';
  let password = '';
  let newPassword = '';
  let confirmPassword = '';
  let passwordStrength = 0;
  let autoLockTimer = null;
  let autoLockCountdown = 0;
  let isLoading = false;

  async function getSessionState() {
    try {
      const response = await invoke('get_session_state');
      if (response.ok) {
        sessionState = response.ok.state;
        vaultPath = response.ok.vault_path || 'No vault open';
        error = '';
      } else {
        error = response.error;
      }
    } catch (e) {
      error = `Failed to get session state: ${e}`;
    }
  }

  async function createNewVault() {
    if (newPassword !== confirmPassword) {
      error = 'Passwords do not match';
      return;
    }
    if (newPassword.length < 8) {
      error = 'Password must be at least 8 characters';
      return;
    }

    try {
      const filePath = await save({
        title: 'Create New Vault',
        filters: [{ name: 'VoidPad Vault', extensions: ['vpad'] }],
        defaultPath: 'my-vault.vpad'
      });

      if (!filePath) return; // User cancelled

      isLoading = true;
      const response = await invoke('create_vault', { path: filePath, password: newPassword });
      
      if (response.ok) {
        newPassword = '';
        confirmPassword = '';
        await getSessionState();
        startAutoLockTimer();
      } else {
        error = response.error;
      }
    } catch (e) {
      error = `Failed to create vault: ${e}`;
    } finally {
      isLoading = false;
    }
  }

  async function openExistingVault() {
    try {
      const filePath = await open({
        title: 'Open Vault',
        filters: [{ name: 'VoidPad Vault', extensions: ['vpad'] }],
        multiple: false
      });

      if (!filePath) return; // User cancelled

      isLoading = true;
      const response = await invoke('open_vault', { path: filePath });
      
      if (response.ok) {
        await getSessionState();
      } else {
        error = response.error;
      }
    } catch (e) {
      error = `Failed to open vault: ${e}`;
    } finally {
      isLoading = false;
    }
  }

  async function unlockVault() {
    if (!password) {
      error = 'Please enter password';
      return;
    }

    try {
      isLoading = true;
      const response = await invoke('unlock_vault', { password });
      
      if (response.ok) {
        password = '';
        await getSessionState();
        startAutoLockTimer();
      } else {
        error = response.error;
      }
    } catch (e) {
      error = `Failed to unlock vault: ${e}`;
    } finally {
      isLoading = false;
    }
  }

  async function lockVault() {
    try {
      isLoading = true;
      const response = await invoke('lock_vault');
      
      if (response.ok) {
        stopAutoLockTimer();
        await getSessionState();
      } else {
        error = response.error;
      }
    } catch (e) {
      error = `Failed to lock vault: ${e}`;
    } finally {
      isLoading = false;
    }
  }

  async function closeVault() {
    try {
      isLoading = true;
      const response = await invoke('close_vault');
      
      if (response.ok) {
        stopAutoLockTimer();
        await getSessionState();
      } else {
        error = response.error;
      }
    } catch (e) {
      error = `Failed to close vault: ${e}`;
    } finally {
      isLoading = false;
    }
  }

  async function updateActivity() {
    try {
      await invoke('update_activity');
    } catch (e) {
      console.error('Failed to update activity:', e);
    }
  }

  async function checkAutoLock() {
    try {
      const response = await invoke('check_auto_lock');
      if (response.ok && response.ok === true) {
        await lockVault();
      }
    } catch (e) {
      console.error('Failed to check auto-lock:', e);
    }
  }

  function startAutoLockTimer() {
    stopAutoLockTimer();
    autoLockCountdown = 300; // 5 minutes
    autoLockTimer = setInterval(() => {
      autoLockCountdown--;
      if (autoLockCountdown <= 0) {
        checkAutoLock();
      }
    }, 1000);
  }

  function stopAutoLockTimer() {
    if (autoLockTimer) {
      clearInterval(autoLockTimer);
      autoLockTimer = null;
      autoLockCountdown = 0;
    }
  }

  function calculatePasswordStrength(pwd) {
    let strength = 0;
    if (pwd.length >= 8) strength += 25;
    if (pwd.length >= 12) strength += 25;
    if (/[a-z]/.test(pwd) && /[A-Z]/.test(pwd)) strength += 25;
    if (/[0-9]/.test(pwd)) strength += 12;
    if (/[^a-zA-Z0-9]/.test(pwd)) strength += 13;
    return Math.min(100, strength);
  }

  $: passwordStrength = calculatePasswordStrength(newPassword);
  $: strengthLabel = passwordStrength < 40 ? 'Weak' : passwordStrength < 70 ? 'Medium' : 'Strong';
  $: strengthColor = passwordStrength < 40 ? '#dc3545' : passwordStrength < 70 ? '#ffc107' : '#28a745';

  function handleActivity() {
    if (sessionState === 'Unlocked') {
      updateActivity();
      autoLockCountdown = 300; // Reset countdown
    }
  }

  onMount(() => {
    getSessionState();
    document.addEventListener('mousemove', handleActivity);
    document.addEventListener('keydown', handleActivity);
  });

  onDestroy(() => {
    stopAutoLockTimer();
    document.removeEventListener('mousemove', handleActivity);
    document.removeEventListener('keydown', handleActivity);
  });
</script>

<main>
  <div class="container">
    <h1>🔒 VoidPad Desktop</h1>
    
    <div class="status-card">
      <h2>Session Status</h2>
      <div class="status-badge" class:unlocked={sessionState === 'Unlocked'} 
           class:locked={sessionState === 'Locked'}>
        {sessionState}
      </div>
      {#if vaultPath && vaultPath !== 'No vault open'}
        <p class="vault-path"><strong>Vault:</strong> {vaultPath}</p>
      {/if}
      {#if sessionState === 'Unlocked' && autoLockCountdown > 0}
        <p class="auto-lock-timer">
          🕐 Auto-lock in: {Math.floor(autoLockCountdown / 60)}:{String(autoLockCountdown % 60).padStart(2, '0')}
        </p>
      {/if}
    </div>

    {#if error}
      <div class="error">{error}</div>
    {/if}

    {#if sessionState === 'NoVault'}
      <div class="action-card">
        <h2>Get Started</h2>
        <div class="button-group">
          <button class="btn-primary" on:click={createNewVault} disabled={isLoading}>
            📝 Create New Vault
          </button>
          <button class="btn-secondary" on:click={openExistingVault} disabled={isLoading}>
            📂 Open Existing Vault
          </button>
        </div>
      </div>

      <div class="create-vault-form">
        <h3>Create New Vault</h3>
        <div class="form-group">
          <label for="newPassword">Password</label>
          <input 
            id="newPassword"
            type="password" 
            bind:value={newPassword} 
            placeholder="Enter password (min 8 characters)"
            disabled={isLoading}
          />
        </div>
        
        {#if newPassword}
          <div class="password-strength">
            <div class="strength-bar">
              <div class="strength-fill" style="width: {passwordStrength}%; background: {strengthColor}"></div>
            </div>
            <span class="strength-label" style="color: {strengthColor}">{strengthLabel}</span>
          </div>
        {/if}

        <div class="form-group">
          <label for="confirmPassword">Confirm Password</label>
          <input 
            id="confirmPassword"
            type="password" 
            bind:value={confirmPassword} 
            placeholder="Confirm password"
            disabled={isLoading}
          />
        </div>

        <button 
          class="btn-primary" 
          on:click={createNewVault} 
          disabled={isLoading || !newPassword || !confirmPassword}
        >
          {isLoading ? '⏳ Creating...' : '✨ Create Vault'}
        </button>
      </div>
    {/if}

    {#if sessionState === 'Locked'}
      <div class="action-card">
        <h2>Unlock Vault</h2>
        <div class="form-group">
          <label for="password">Password</label>
          <input 
            id="password"
            type="password" 
            bind:value={password} 
            placeholder="Enter password"
            on:keydown={(e) => e.key === 'Enter' && unlockVault()}
            disabled={isLoading}
          />
        </div>
        <div class="button-group">
          <button class="btn-primary" on:click={unlockVault} disabled={isLoading || !password}>
            {isLoading ? '⏳ Unlocking...' : '🔓 Unlock'}
          </button>
          <button class="btn-secondary" on:click={closeVault} disabled={isLoading}>
            ✖ Close Vault
          </button>
        </div>
      </div>
    {/if}

    {#if sessionState === 'Unlocked'}
      <div class="action-card">
        <h2>Vault Actions</h2>
        <div class="button-group">
          <button class="btn-warning" on:click={lockVault} disabled={isLoading}>
            🔒 Lock Vault
          </button>
          <button class="btn-secondary" on:click={closeVault} disabled={isLoading}>
            ✖ Close Vault
          </button>
        </div>
        <p class="info-text">Your vault is unlocked and ready to use.</p>
      </div>
    {/if}

    <button class="btn-link" on:click={getSessionState} disabled={isLoading}>
      🔄 Refresh Status
    </button>
  </div>
</main>

<style>
  :global(body) {
    margin: 0;
    padding: 0;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', 'Roboto', 'Oxygen',
      'Ubuntu', 'Cantarell', 'Fira Sans', 'Droid Sans', 'Helvetica Neue', sans-serif;
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    min-height: 100vh;
  }

  main {
    display: flex;
    justify-content: center;
    align-items: center;
    min-height: 100vh;
    padding: 20px;
  }

  .container {
    background: white;
    border-radius: 12px;
    padding: 40px;
    box-shadow: 0 10px 40px rgba(0, 0, 0, 0.2);
    max-width: 600px;
    width: 100%;
  }

  h1 {
    margin-top: 0;
    color: #333;
    text-align: center;
    font-size: 32px;
  }

  h2 {
    margin-top: 0;
    color: #555;
    font-size: 20px;
  }

  h3 {
    color: #666;
    font-size: 18px;
    margin-top: 30px;
    margin-bottom: 15px;
  }

  .status-card {
    background: #f8f9fa;
    border-radius: 8px;
    padding: 20px;
    margin-bottom: 20px;
  }

  .status-badge {
    display: inline-block;
    padding: 8px 16px;
    border-radius: 20px;
    font-weight: 600;
    font-size: 14px;
    background: #6c757d;
    color: white;
    margin-bottom: 10px;
  }

  .status-badge.unlocked {
    background: #28a745;
  }

  .status-badge.locked {
    background: #ffc107;
    color: #333;
  }

  .vault-path {
    color: #666;
    font-size: 14px;
    word-break: break-all;
    margin: 10px 0;
  }

  .auto-lock-timer {
    color: #667eea;
    font-weight: 600;
    font-size: 14px;
    margin-top: 10px;
  }

  .action-card {
    background: #f8f9fa;
    border-radius: 8px;
    padding: 20px;
    margin-bottom: 20px;
  }

  .create-vault-form {
    margin-top: 20px;
  }

  .form-group {
    margin-bottom: 15px;
  }

  label {
    display: block;
    color: #555;
    font-weight: 600;
    margin-bottom: 5px;
    font-size: 14px;
  }

  input {
    width: 100%;
    padding: 10px;
    border: 2px solid #e0e0e0;
    border-radius: 6px;
    font-size: 14px;
    box-sizing: border-box;
    transition: border-color 0.3s;
  }

  input:focus {
    outline: none;
    border-color: #667eea;
  }

  input:disabled {
    background: #f5f5f5;
    cursor: not-allowed;
  }

  .password-strength {
    margin: 10px 0;
  }

  .strength-bar {
    height: 8px;
    background: #e0e0e0;
    border-radius: 4px;
    overflow: hidden;
    margin-bottom: 5px;
  }

  .strength-fill {
    height: 100%;
    transition: width 0.3s, background 0.3s;
    border-radius: 4px;
  }

  .strength-label {
    font-size: 12px;
    font-weight: 600;
  }

  .button-group {
    display: flex;
    gap: 10px;
    margin-top: 15px;
  }

  button {
    padding: 12px 24px;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    font-size: 16px;
    font-weight: 600;
    transition: all 0.3s;
    flex: 1;
  }

  .btn-primary {
    background: #667eea;
    color: white;
  }

  .btn-primary:hover:not(:disabled) {
    background: #5568d3;
    transform: translateY(-2px);
    box-shadow: 0 4px 12px rgba(102, 126, 234, 0.4);
  }

  .btn-secondary {
    background: #6c757d;
    color: white;
  }

  .btn-secondary:hover:not(:disabled) {
    background: #5a6268;
    transform: translateY(-2px);
    box-shadow: 0 4px 12px rgba(108, 117, 125, 0.4);
  }

  .btn-warning {
    background: #ffc107;
    color: #333;
  }

  .btn-warning:hover:not(:disabled) {
    background: #e0a800;
    transform: translateY(-2px);
    box-shadow: 0 4px 12px rgba(255, 193, 7, 0.4);
  }

  .btn-link {
    background: transparent;
    color: #667eea;
    padding: 8px 16px;
    font-size: 14px;
    margin-top: 20px;
    width: 100%;
  }

  .btn-link:hover:not(:disabled) {
    background: #f0f0f0;
  }

  button:disabled {
    opacity: 0.6;
    cursor: not-allowed;
    transform: none !important;
  }

  .error {
    color: #dc3545;
    background: #f8d7da;
    padding: 12px;
    border-radius: 6px;
    margin-bottom: 20px;
    border-left: 4px solid #dc3545;
    font-size: 14px;
  }

  .info-text {
    color: #666;
    font-size: 14px;
    margin-top: 15px;
    text-align: center;
  }
</style>
