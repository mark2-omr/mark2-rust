import { create, createIcon } from './dom.js';
import { t } from './texts.js';

const DURATION = 6_000;

/** Shows a message in the corner of the window for a few seconds. */
export function showMessage(text, icon = 'done', className = '') {
  const close = create('button', { type: 'button', title: t('close') }, createIcon('close'));
  const message = create('div', { className: `message ${className}` }, createIcon(icon), text, close);
  close.addEventListener('click', () => message.remove());
  setTimeout(() => message.remove(), DURATION);
  document.getElementById('messages').append(message);
}

export function showError(text) {
  showMessage(text, 'error', 'message-error');
}
