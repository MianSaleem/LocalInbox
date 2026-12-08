import Inbox from '@views/Inbox.svelte';
import Settings from '@views/Settings.svelte';
import Attachments from '@views/Attachments.svelte';

export const routes = {
  '/': Inbox,
  '/inbox': Inbox,
  '/attachments': Attachments,
  '/settings': Settings,
  '*': Inbox,
};
