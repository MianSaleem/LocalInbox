<script>
  import { invoke } from '@tauri-apps/api/core';
  import { relaunch } from '@tauri-apps/plugin-process';
  import { isPermissionGranted, requestPermission, sendNotification } from '@tauri-apps/plugin-notification';

  import { onMount, tick } from 'svelte';
  import { link } from 'svelte-spa-router';
  import { fly, scale } from 'svelte/transition';

  import Loading from '@shared/Loading.svelte';
  import { _state, _online } from '@stores/AppState';
  import { notifications } from '@stores/Notifications';
  import CopySettings from '@shared/CopySettings.svelte';
  import { clickOutside } from '@helpers/clickOutside.js';
  import { startServices, openNative } from '@helpers/helpers';

  let port = $state('2525');
  let showMenu = $state(false);
  let updating = $state(false);
  let ipAddress = $state('127.0.0.1');
  let forwardEmail = $state(/** @type {import('@stores/AppState').ForwardSettings} */ ({ enable: false }));

  let settingOptions = [
    { id: 'CodeIgniter', name: 'CodeIgniter' },
    { id: 'Laravel', name: 'Laravel' },
    { id: 'Symfony', name: 'Symfony' },
    { id: 'WordPress', name: 'WordPress' },
    { id: 'Yii Framework', name: 'Yii Framework' },
    { id: 'Nodemailer', name: 'Nodemailer' },
    { id: 'Django', name: 'Django' },
    { id: 'Ruby on Rails', name: 'Ruby on Rails' },
    // { id: 'Ruby (net/smtp)', name: 'Ruby (net/smtp)' },
    { id: 'Others', name: 'SMTP Settings' },
  ];
  let selectedOption = $state(settingOptions[3]);

  onMount(() => {
    port = $_state.port;
    ipAddress = $_state.ipAddress;
    forwardEmail = { ...$_state.forwardSettings };
    selectedOption = $_state.framework || settingOptions[3];

    if (document.documentElement.className.match(/\bdark\b/)) {
      _state.update(s => ({ ...s, darkMode: true }));
    }
  });

  async function startServer() {
    await startServices(`${ipAddress}:${port}`);
  }

  async function updateServer() {
    updating = true;
    let port_to_kill = $_state.port;
    localStorage.setItem('port', port);
    localStorage.setItem('ipAddress', ipAddress);
    _state.update(s => ({ ...s, port, ipAddress }));
    await tick();
    await invoke('stop_smtp_server', { port: Number(port_to_kill) }).catch();
    await relaunch();
  }

  function toggleSpamChecking() {
    localStorage.setItem('spamChecking', String(!$_state.spamChecking));
    _state.update(s => ({ ...s, spamChecking: !$_state.spamChecking }));
    notifications.success('Success!', 'Settings has been updated.');
  }

  function toggleDarkMode() {
    localStorage.setItem('darkMode', String(!$_state.darkMode));
    _state.update(s => ({ ...s, darkMode: !$_state.darkMode }));
    notifications.success('Success!', 'Settings has been updated.');
    document.documentElement.setAttribute('data-theme', $_state.darkMode ? 'dark' : 'light');
  }

  async function toggleSystemNotifications() {
    let permissionGranted = await isPermissionGranted();
    if (!permissionGranted) {
      const permission = await requestPermission();
      permissionGranted = permission === 'granted';
    }
    if (permissionGranted) {
      localStorage.setItem('systemNotifications', String(!$_state.systemNotifications));
      _state.update(s => ({ ...s, systemNotifications: !$_state.systemNotifications }));
      notifications.success('Success!', 'Settings has been updated.');
      if ($_state.systemNotifications) {
        sendNotification({ title: 'LocalInbox', body: 'You have enabled notifications.' });
      }
    }
  }

  function toggleSidebar() {
    localStorage.setItem('sidebar', String(!$_state.sidebar));
    _state.update(s => ({ ...s, sidebar: !$_state.sidebar }));
    notifications.success('Success!', 'Settings has been updated.');
  }

  function toggleFlaotingMenu() {
    localStorage.setItem('floatingMenu', String(!$_state.floatingMenu));
    _state.update(s => ({ ...s, floatingMenu: !s.floatingMenu }));
    notifications.success('Success!', 'Settings has been updated.');
  }

  function setOption(i) {
    showMenu = false;
    selectedOption = settingOptions[i];
    _state.update(s => ({ ...s, framework: selectedOption }));
    localStorage.setItem('framework', JSON.stringify(selectedOption));
  }

  function saveForwardSettings() {
    console.log(forwardEmail);
    _state.update(s => ({ ...s, forwardSettings: { ...forwardEmail } }));
    localStorage.setItem('forwardSettings', JSON.stringify(forwardEmail));
    notifications.success('Success!', 'Settings has been updated.');
  }
</script>

<section class="flex-1 flex flex-col gap-4 p-4 h-full">
  <div class="flex items-center justify-between">
    <h3 class="font-bold text-lg text-gray-900">
      Settings
      <span class="text-xs text-gray-500 font-mono font-normal">(Toggle Shortcut: Alt+Shift+E)</span>
    </h3>
    <div class="flex items-center justify-center gap-4">
      <a
        use:link
        href="/inbox"
        class="inline-flex items-center space-x-2 px-3 -my-1 py-1 sm:text-sm bg-gray-700 font-bold rounded-md text-gray-100 border border-gray-700 focus:outline-hidden focus:ring-1 focus:z-10 focus:ring-blue-300 focus:border-blue-300 hover:bg-gray-800"
      >
        Go to Inbox
      </a>
    </div>
  </div>

  <div class="bg-white rounded-lg shadow-sm">
    <div class="flex items-center space-x-3 py-3 px-4 border-b border-gray-200">
      <div class="min-w-0 flex-1">
        <h3 class="leading-6 font-bold text-gray-900">
          {selectedOption.name}
        </h3>
      </div>
      <div class="shrink-0 self-center flex">
        <div class="relative z-10 inline-block text-left" use:clickOutside onclick_outside={() => (showMenu = false)}>
          <div>
            <button
              type="button"
              onclick={() => (showMenu = !showMenu)}
              class="inline-flex justify-center w-full rounded-md border hover:border-gray-300 shadow-xs p-1 bg-white text-sm font-bold text-gray-700 hover:bg-gray-50 focus:outline-hidden focus:ring-2 focus:ring-offset-2 focus:ring-offset-gray-100 focus:ring-blue-500 {showMenu
                ? 'border-gray-300'
                : 'border-transparent'}"
              id="menu-button"
              aria-label="Choose framework"
              aria-expanded={showMenu}
              aria-haspopup="true"
            >
              <svg class="h-5 w-5" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor" aria-hidden="true">
                <path d="M10 6a2 2 0 110-4 2 2 0 010 4zM10 12a2 2 0 110-4 2 2 0 010 4zM10 18a2 2 0 110-4 2 2 0 010 4z" />
              </svg>
            </button>
          </div>
          {#if showMenu}
            <div
              transition:scale|global={{ duration: 200, delay: 0, opacity: 0, start: 0 }}
              class="origin-top-right absolute right-0 mt-4 w-48 shadow-lg focus:outline-hidden"
            >
              <div class="relative z-10 p-2 w-40 rounded-md bg-white ring-1 ring-black/5 space-y-0.5">
                {#each settingOptions as opt, i}
                  <button
                    onclick={() => setOption(i)}
                    class="{$_state.framework && opt.name == $_state.framework.name ? 'bg-gray-100 text-gray-900' : 'text-gray-700'}
                        w-full text-left cursor-pointer rounded-md hover:bg-gray-100 flex px-2 py-1.5 text-sm"
                  >
                    <span>{opt.name}</span>
                  </button>
                {/each}
              </div>
            </div>
          {/if}
        </div>
      </div>
    </div>
    <div class="flex flex-col px-4 py-5 leading-relaxed">
      <div class="mb-4 text-sm text-gray-600 font-bold">Please click the code section to copy it.</div>
      <p class="pb-4 mb-2 text-sm text-gray-600 border-b border-dashed">
        If you are using Vagrant/Homestead, use
        <code class=" font-bold text-xs py-px px-1 bg-gray-100 rounded-sm">"10.0.2.2"</code> as your SMTP-Host.<br />
        For Docker, use
        <code class=" font-bold text-xs py-px px-1 bg-gray-100 rounded-sm">"host.docker.internal"</code>
        as your SMTP-Host.
      </p>
      <transition-group name="slide-fade" tag="div" mode="out-in">
        {#if selectedOption.name == 'Laravel'}
          <div class="whitespace-pre-wrap text-sm text-gray-600">
            <p class="py-2 text-sm text-gray-600">Use these configuration values in your Laravel applications .env file:</p>

            <h4 class="py-1 font-bold">For Laravel 7+:</h4>
            <code class="relative block bg-gray-100 shadow-xs rounded-lg p-4 text-gray-700 font-mono">
              <CopySettings /><span class="font-mono select-text"
                >{@html `MAIL_MAILER=smtp\nMAIL_HOST=${ipAddress}\nMAIL_PORT=${port}\nMAIL_USERNAME=null\nMAIL_PASSWORD=null\nMAIL_ENCRYPTION=null`}
              </span>
            </code>

            <h4 class="pb-1 pt-1">
              For Laravel 6 and below: Please change <code>MAIL_MAILER</code> in above code to <code>MAIL_DRIVER</code>
            </h4>
          </div>
        {:else if selectedOption.name == 'Django'}
          <div class="whitespace-pre-wrap text-sm text-gray-600">
            <p class="py-2 text-sm text-gray-600">
              You can start by adding the following to <code class=" font-bold text-xs py-px px-1 bg-gray-100 rounded-sm">settings.py</code>
            </p>
            <code class="relative block bg-gray-100 shadow-xs rounded-lg p-4 text-gray-700 font-mono">
              <CopySettings /><span class="font-mono select-text"
                >{@html `EMAIL_BACKEND = 'django.core.mail.backends.smtp.EmailBackend'\nEMAIL_HOST = '${ipAddress}'\nEMAIL_PORT = ${port}\nEMAIL_HOST_USER = ''\nEMAIL_HOST_PASSWORD = ''\nEMAIL_USE_TLS = False`}
              </span>
            </code>
          </div>
        {:else if selectedOption.name == 'Symfony'}
          <div class="whitespace-pre-wrap text-sm text-gray-600">
            <p class="py-2 text-sm text-gray-600">
              Symfony uses SwiftMailerBundle to send emails. You can find more information on how to send email in <button
                onclick={() => openNative('https://symfony.com/doc/current/mailer.html')}>docs</button
              >.
            </p>
            <p>To get started you need to modify .env file in your project directory and set MAILER_URL value:</p>

            <code class="relative block bg-gray-100 shadow-xs rounded-lg p-4 text-gray-700 font-mono">
              <CopySettings /><span class="font-mono select-text"
                >{@html `MAILER_URL=smtp://${ipAddress}:${port}?encryption=null&auth_mode=null`}
              </span>
            </code>
          </div>
        {:else if selectedOption.name == 'CodeIgniter'}
          <div class="whitespace-pre-wrap text-sm text-gray-600">
            <p class="py-2 text-sm text-gray-600">
              CodeIgniter comes with an email library. You can found detailed usage instructions at the <button
                onclick={() => openNative('https://www.codeigniter.com/user_guide/libraries/email.html')}>CodeIgniter documentation</button
              >.
            </p>
            <p>
              Put this config to the <code class=" font-bold text-xs py-px px-1 bg-gray-100 rounded-sm">application/config/email.php</code> file
            </p>

            <code class="relative block bg-gray-100 shadow-xs rounded-lg p-4 text-gray-700 font-mono">
              <CopySettings /><span class="font-mono select-text"
                >{@html `$config = [\n\t'protocol' => 'smtp', \n\t'smtp_host' => '${ipAddress}',\n\t'smtp_port' => ${port}, \n\t'smtp_user' => '', \n\t'smtp_pass' => ''\n];`}
              </span>
            </code>
          </div>
        {:else if selectedOption.name == 'WordPress'}
          <div class="whitespace-pre-wrap text-sm text-gray-600">
            <p class="py-2 text-sm text-gray-600">You can configure your WordPress site to send mails to Test email by using :</p>

            <code class="relative block bg-gray-100 shadow-xs rounded-lg p-4 text-gray-700 font-mono">
              <CopySettings /><span class="font-mono select-text"
                >{@html `function test_mail($phpmailer) {\n\t$phpmailer->isSMTP();\n\t$phpmailer->Host = '${ipAddress}';\n\t$phpmailer->Port = ${port};\n\t$phpmailer->SMTPAuth = false;\n}\n\nadd_action('phpmailer_init', 'test_mail');`}
              </span>
            </code>
          </div>
        {:else if selectedOption.name == 'Yii Framework'}
          <div class="whitespace-pre-wrap text-sm text-gray-600">
            <p class="py-2 text-sm text-gray-600">You can find documentation for sending emails using SMTP in Yii Framework.</p>
            <p>In your config file add:</p>

            <code class="relative block bg-gray-100 shadow-xs rounded-lg p-4 text-gray-700 font-mono">
              <CopySettings /><!-- prettier-ignore -->
              <span class="font-mono select-text">{@html `'components' => [\n\t'mailer' => [\n\t\t'class' => 'yii\\swiftmailer\\Mailer',\n\t\t'enableSwiftMailerLogging' => true,\n\t\t'transport' => [\n\t\t\t'class' => 'Swift_SmtpTransport',\n\t\t\t'host' => '${ipAddress}',\n\t\t\t'port' => ${port},\n\t\t],\n\t],\n],`}
                </span>
            </code>
          </div>
        {:else if selectedOption.name == 'Nodemailer'}
          <div class="whitespace-pre-wrap text-sm text-gray-600">
            <p class="py-2 text-sm text-gray-600">Nodemailer is an easy to use module to send e-mails with Node.JS:<br /></p>

            <code class="relative block bg-gray-100 shadow-xs rounded-lg p-4 text-gray-700 font-mono">
              <CopySettings /><span class="font-mono select-text"
                >{@html `let transport = nodemailer.createTransport({\n\thost: '${ipAddress}',\n\tport: ${port},\n});`}
              </span>
            </code>
          </div>
        {:else if selectedOption.name == 'Ruby on Rails'}
          <div class="whitespace-pre-wrap text-sm text-gray-600">
            <p class="py-2 text-sm text-gray-600">
              In config/environments//*.rb specify ActionMailer defaults for your development or staging servers:
            </p>

            <code class="relative block bg-gray-100 shadow-xs rounded-lg p-4 text-gray-700 font-mono">
              <CopySettings /><span class="font-mono select-text"
                >{@html `config.action_mailer.delivery_method = :smtp \nconfig.action_mailer.smtp_settings = {\n\t:address => '${ipAddress}',\n\t:domain => '${ipAddress}',\n\t:port => '${port}',\n}`}
              </span>
            </code>
          </div>
        {:else if selectedOption.name == 'Ruby (net/smtp)'}
          <div class="whitespace-pre-wrap text-sm text-gray-600">
            <p class="py-2 text-sm text-gray-600">Sending email using net/smtp from Ruby stdlib:</p>

            <code class="relative block bg-gray-100 shadow-xs rounded-lg p-4 text-gray-700 font-mono">
              <CopySettings /><span class="font-mono select-text"
                >{@html `require 'net/smtp'\n\nmessage = <<-END.split(&quot;\\n&quot;).map!(&:strip).join(&quot;\\n&quot;)\nFrom: Private Person &lt;from@testmail.cc&gt;\nTo: A Test User &lt;to@testmail.cc&gt;\nSubject: Test email!\n\nThis is a test e-mail message from Test email.\nEND\n\nNet::SMTP.start('${ipAddress}',\n\t\t\t\t\t\t${port},\n\t\t\t\t\t\t'${ipAddress}') do |smtp|\nsmtp.send_message message, 'from@testmail.cc',\n\t\t\t\t\t\t\t\t\t\t\t\t\t'to@testmail.cc'\nend`}
              </span>
            </code>
          </div>
        {:else if selectedOption.name == 'SMTP Settings'}
          <div class="whitespace-pre-wrap text-sm text-gray-600">
            <p class="py-2 text-sm text-gray-600">You can use the following as configuration.</p>
            <code class="relative block bg-gray-100 shadow-xs rounded-lg p-4 text-gray-700 font-mono">
              <CopySettings /><span class="font-mono select-text"
                >{@html `HOST = '${ipAddress}'\nPORT = ${port}\nUSER = ''\nPASS = ''\nSSL  =\nTLS  =`}
              </span>
            </code>
          </div>
        {/if}
      </transition-group>
    </div>
  </div>

  <div class="p-4 bg-white rounded-lg shadow-sm w-full flex flex-wrap items-center gap-y-4 gap-x-8">
    <div class="flex items-center gap-1 w-full md:w-auto">
      <button
        type="button"
        onclick={() => toggleSidebar()}
        class="{$_state.sidebar
          ? 'bg-blue-600'
          : 'bg-gray-200'} relative mr-3 inline-flex shrink-0 h-6 w-11 border-2 border-transparent rounded-full cursor-pointer transition-colors ease-in-out duration-200 focus:outline-hidden focus:ring-2 focus:ring-offset-2 focus:ring-blue-500"
        role="switch"
        aria-checked={!!$_state.sidebar}
        aria-label="Enable sidebar menu"
      >
        <span
          aria-hidden="true"
          class="{$_state.sidebar
            ? 'translate-x-5'
            : 'translate-x-0'} pointer-events-none inline-block h-5 w-5 rounded-full bg-white shadow transform ring-0 transition ease-in-out duration-200"></span>
      </button>
      <button type="button" class="leading-6 text-gray-900" onclick={() => toggleSidebar()}>
        <span class="text-sm font-bold text-gray-900">Enable Sidebar Menu</span>
      </button>
    </div>

    <div class="flex items-center gap-1 w-full lg:w-auto">
      <button
        type="button"
        onclick={() => toggleFlaotingMenu()}
        class="{$_state.floatingMenu
          ? 'bg-blue-600'
          : 'bg-gray-200'} relative mr-3 inline-flex shrink-0 h-6 w-11 border-2 border-transparent rounded-full cursor-pointer transition-colors ease-in-out duration-200 focus:outline-hidden focus:ring-2 focus:ring-offset-2 focus:ring-blue-500"
        role="switch"
        aria-checked={!!$_state.floatingMenu}
        aria-label="Enable floating menu"
      >
        <span
          aria-hidden="true"
          class="{$_state.floatingMenu
            ? 'translate-x-5'
            : 'translate-x-0'} pointer-events-none inline-block h-5 w-5 rounded-full bg-white shadow transform ring-0 transition ease-in-out duration-200"></span>
      </button>
      <button type="button" class="leading-6 text-gray-900" onclick={() => toggleFlaotingMenu()}>
        <span class="text-sm font-bold text-gray-900">Enable Floating Menu</span>
      </button>
    </div>

    <!-- {#if $_state.systemNotifications} -->
    <div class="flex items-center gap-1 w-full lg:w-auto">
      <button
        type="button"
        onclick={() => toggleSystemNotifications()}
        class="{$_state.systemNotifications
          ? 'bg-blue-600'
          : 'bg-gray-200'} relative mr-3 inline-flex shrink-0 h-6 w-11 border-2 border-transparent rounded-full cursor-pointer transition-colors ease-in-out duration-200 focus:outline-hidden focus:ring-2 focus:ring-offset-2 focus:ring-blue-500"
        role="switch"
        aria-checked={!!$_state.systemNotifications}
        aria-label="Enable system notifications"
      >
        <span
          aria-hidden="true"
          class="{$_state.systemNotifications
            ? 'translate-x-5'
            : 'translate-x-0'} pointer-events-none inline-block h-5 w-5 rounded-full bg-white shadow transform ring-0 transition ease-in-out duration-200"></span>
      </button>
      <button type="button" class="leading-6 text-gray-900" onclick={() => toggleSystemNotifications()}>
        <span class="text-sm font-bold text-gray-900">Enable System Notifications </span>
      </button>
    </div>
    <!-- {/if} -->
  </div>

  <div class="p-4 bg-white rounded-lg shadow-sm w-full flex items-center gap-1">
    <button
      type="button"
      onclick={() => toggleSpamChecking()}
      class="{$_state.spamChecking
        ? 'bg-blue-600'
        : 'bg-gray-200'} relative mr-3 inline-flex shrink-0 h-6 w-11 border-2 border-transparent rounded-full cursor-pointer transition-colors ease-in-out duration-200 focus:outline-hidden focus:ring-2 focus:ring-offset-2 focus:ring-blue-500"
      role="switch"
      aria-checked={!!$_state.spamChecking}
        aria-label="Enable spam checking"
    >
      <span
        aria-hidden="true"
        class="{$_state.spamChecking
          ? 'translate-x-5'
          : 'translate-x-0'} pointer-events-none inline-block h-5 w-5 rounded-full bg-white shadow transform ring-0 transition ease-in-out duration-200"></span>
    </button>
    <button type="button" class="leading-6 text-gray-900 text-left" onclick={() => toggleSpamChecking()}>
      <span class="text-sm font-bold text-gray-900">Enable spam checking </span>
      <div class="text-sm text-gray-500">(internet connection is required to retrieve Spam-Score information)</div>
    </button>
  </div>

  <div>
    <div class="bg-white rounded-lg shadow-sm">
      <div class="p-4 border-b border-gray-200">
        <h3 class="leading-6 font-bold text-gray-900">SMTP configuration</h3>
      </div>
      <div class="relative flex justify-between px-4 py-5">
        <div class="flex just -space-x-px {updating === true ? 'opacity-50' : ''}">
          <div class="w-48">
            <label for="ip-address" class="block text-sm text-gray-700 ml-2">IP Address</label>
            <input
              type="text"
              id="ip-address"
              name="ip-address"
              disabled={updating}
              bind:value={ipAddress}
              placeholder="IP Address"
              class="relative block w-full sm:text-sm bg-transparent border-gray-300 rounded-none rounded-l-md focus:z-10 focus:ring-blue-300 focus:border-blue-300"
            />
          </div>
          <div class="w-24">
            <label for="port" class="block text-sm text-gray-700 ml-2">Port</label>
            <input
              id="port"
              type="text"
              name="port"
              bind:value={port}
              placeholder="Port"
              disabled={updating}
              class="block w-full relative sm:text-sm bg-transparent border-gray-300 rounded-none focus:z-10 focus:ring-blue-300 focus:border-blue-300"
            />
          </div>
          <div>
            <label for="start-server" class="block text-sm font-bold text-gray-700">&nbsp;</label>
            <!-- <button
              type="button"
              onclick={() => startServer()}
              class="-ml-px relative inline-flex items-center space-x-2 px-4 py-2 sm:text-sm bg-gray-700 font-bold rounded-r-md text-gray-100 border border-gray-700 focus:outline-hidden focus:ring-1 focus:z-10 focus:ring-blue-300 focus:border-blue-300 {$_state.srvStatus ===
              true
                ? 'cursor-not-allowed'
                : 'hover:bg-gray-800'}"
              disabled={$_state.srvStatus === true}
            >
              Start Server
            </button> -->
            <button
              type="button"
              disabled={updating}
              onclick={() => updateServer()}
              class="-ml-px relative inline-flex items-center space-x-2 px-4 py-2 sm:text-sm bg-gray-700 font-bold rounded-r-md text-gray-100 border border-gray-700 focus:outline-hidden focus:ring-1 focus:z-10 focus:ring-blue-300 focus:border-blue-300 hover:bg-gray-800"
            >
              Save & Restart
              {#if updating}
                <Loading imageOnly={true} size="w-5 h-5 ml-3" />
              {/if}
            </button>
          </div>
        </div>
        <!-- {#if $_state.srvStatus === true}
          <div>
            <label for="start-server" class="block text-sm font-bold text-gray-700">&nbsp;</label>
            <button
              type="button"
              onclick={() => stopServer()}
              class="-ml-px relative inline-flex items-center space-x-2 px-4 py-2 sm:text-sm bg-red-700 font-bold rounded-md text-red-100 border border-red-700 focus:outline-hidden focus:ring-1 focus:z-10 focus:ring-blue-300 focus:border-blue-300 hover:bg-red-800"
            >
              Stop Server
            </button>
          </div>
        {/if} -->
      </div>
    </div>
  </div>

  <div class="">
    <div class="bg-white rounded-lg shadow-sm">
      <div class="p-4 flex items-center justify-between">
        <h3 class="leading-6 font-bold text-gray-900">Forward emails</h3>
        <button
          type="button"
          onclick={() => (forwardEmail.enable = !forwardEmail.enable)}
          class="{forwardEmail.enable
            ? 'bg-blue-600'
            : 'bg-gray-200'} relative inline-flex shrink-0 h-6 w-11 border-2 border-transparent rounded-full cursor-pointer transition-colors ease-in-out duration-200 focus:outline-hidden focus:ring-2 focus:ring-offset-2 focus:ring-blue-500"
          role="switch"
          aria-checked={!!forwardEmail.enable}
        aria-label="Forward emails"
        >
          <span
            aria-hidden="true"
            class="{forwardEmail.enable
              ? 'translate-x-5'
              : 'translate-x-0'} pointer-events-none inline-block h-5 w-5 rounded-full bg-white shadow transform ring-0 transition ease-in-out duration-200"></span>
        </button>
      </div>
      {#if forwardEmail.enable}
        <div class="relative flex flex-col px-4 py-5 border-t border-gray-200">
          <div class="flex flex-wrap gap-4">
            <div class="w-64">
              <label for="forward-host" class="block text-sm text-gray-700 ml-2">Host</label>
              <input
                type="text"
                id="forward-host"
                placeholder="Host"
                name="forward-host"
                bind:value={forwardEmail.host}
                class="relative block w-full sm:text-sm bg-transparent border-gray-300 rounded-md focus:z-10 focus:ring-blue-300 focus:border-blue-300"
              />
            </div>
            <div class="w-64">
              <label for="port" class="block text-sm text-gray-700 ml-2">Port</label>
              <input
                type="text"
                id="forward-port"
                placeholder="Port"
                name="forward-port"
                bind:value={forwardEmail.port}
                class="block w-full relative sm:text-sm bg-transparent border-gray-300 rounded-md focus:z-10 focus:ring-blue-300 focus:border-blue-300"
              />
            </div>
            <div class="w-64">
              <label for="forward-username" class="block text-sm text-gray-700 ml-2">Username</label>
              <input
                type="text"
                id="forward-username"
                placeholder="Username"
                name="forward-username"
                bind:value={forwardEmail.username}
                class="relative block w-full sm:text-sm bg-transparent border-gray-300 rounded-md focus:z-10 focus:ring-blue-300 focus:border-blue-300"
              />
            </div>
            <div class="w-64">
              <label for="forward-password" class="block text-sm text-gray-700 ml-2">Password</label>
              <input
                type="password"
                id="forward-password"
                placeholder="Password"
                name="forward-password"
                bind:value={forwardEmail.password}
                class="relative block w-full sm:text-sm bg-transparent border-gray-300 rounded-md focus:z-10 focus:ring-blue-300 focus:border-blue-300"
              />
            </div>
            <div class="w-full flex items-center">
              <button
                type="button"
                onclick={() => (forwardEmail.forward_all = !forwardEmail.forward_all)}
                class="{forwardEmail.forward_all
                  ? 'bg-blue-600'
                  : 'bg-gray-200'} relative inline-flex shrink-0 h-6 w-11 border-2 border-transparent rounded-full cursor-pointer transition-colors ease-in-out duration-200 focus:outline-hidden focus:ring-2 focus:ring-offset-2 focus:ring-blue-500"
                role="switch"
                aria-checked={!!forwardEmail.forward_all}
        aria-label="Forward all email when received"
              >
                <span
                  aria-hidden="true"
                  class="{forwardEmail.forward_all
                    ? 'translate-x-5'
                    : 'translate-x-0'} pointer-events-none inline-block h-5 w-5 rounded-full bg-white shadow transform ring-0 transition ease-in-out duration-200"></span>
              </button>
              <button
                type="button"
                class="ml-3 leading-6 text-gray-900 text-sm"
                onclick={() => (forwardEmail.forward_all = !forwardEmail.forward_all)}
              >
                Forward all email when received
              </button>
            </div>
            <div class="w-full flex items-center">
              <button
                type="button"
                onclick={() => (forwardEmail.different_email = !forwardEmail.different_email)}
                class="{forwardEmail.different_email
                  ? 'bg-blue-600'
                  : 'bg-gray-200'} relative inline-flex shrink-0 h-6 w-11 border-2 border-transparent rounded-full cursor-pointer transition-colors ease-in-out duration-200 focus:outline-hidden focus:ring-2 focus:ring-offset-2 focus:ring-blue-500"
                role="switch"
                aria-checked={!!forwardEmail.different_email}
        aria-label="Forward to different email address"
              >
                <span
                  aria-hidden="true"
                  class="{forwardEmail.different_email
                    ? 'translate-x-5'
                    : 'translate-x-0'} pointer-events-none inline-block h-5 w-5 rounded-full bg-white shadow transform ring-0 transition ease-in-out duration-200"></span>
              </button>
              <button
                type="button"
                class="ml-3 leading-6 text-gray-900 text-sm"
                onclick={() => (forwardEmail.different_email = !forwardEmail.different_email)}
              >
                Forward to different email address
              </button>
            </div>
            {#if forwardEmail.different_email}
              <div class="w-64">
                <label for="forward-to_email" class="block text-sm text-gray-700 ml-2">Email Addrees</label>
                <input
                  type="text"
                  id="forward-to_email"
                  name="forward-to_email"
                  bind:value={forwardEmail.to_email}
                  placeholder="Forward Email Address"
                  class="relative block w-full sm:text-sm bg-transparent border-gray-300 rounded-md focus:z-10 focus:ring-blue-300 focus:border-blue-300"
                />
              </div>
            {/if}
          </div>
          <div>
            <label for="save-forward" class="block text-sm font-bold text-gray-700">&nbsp;</label>
            <button
              type="button"
              onclick={() => saveForwardSettings()}
              class="-ml-px relative inline-flex items-center space-x-2 px-4 py-2 text-sm bg-gray-700 font-bold rounded-md text-gray-100 border border-gray-700 focus:outline-hidden focus:ring-1 focus:z-10 focus:ring-blue-300 focus:border-blue-300"
            >
              Save
            </button>
          </div>
        </div>
      {/if}
    </div>
  </div>

  <div class="p-4 bg-white rounded-lg shadow-sm w-full flex items-center gap-1">
    <button
      type="button"
      onclick={() => toggleDarkMode()}
      class="{$_state.darkMode
        ? 'bg-blue-600'
        : 'bg-gray-200'} relative mr-3 inline-flex shrink-0 h-6 w-11 border-2 border-transparent rounded-full cursor-pointer transition-colors ease-in-out duration-200 focus:outline-hidden focus:ring-2 focus:ring-offset-2 focus:ring-blue-500"
      role="switch"
      aria-checked={!!$_state.darkMode}
        aria-label="Enable dark mode"
    >
      <span
        aria-hidden="true"
        class="{$_state.darkMode
          ? 'translate-x-5'
          : 'translate-x-0'} pointer-events-none inline-block h-5 w-5 rounded-full bg-white shadow transform ring-0 transition ease-in-out duration-200"></span>
    </button>
    <button type="button" class="leading-6 text-gray-900 text-left" onclick={() => toggleDarkMode()}>
      <span class="text-sm font-bold text-gray-900">Enable dark mode </span>
      <div class="text-sm text-gray-500">(experimental feature, this would disturb your image display)</div>
    </button>
  </div>
  <div class="pb-px"></div>
</section>
