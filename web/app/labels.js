import { create } from './dom.js';
import { t } from './texts.js';

/** Creates the labels for the answers of a result that have to be checked. */
export function createLabels({ isError = false, multiple = [], blank = [] }) {
  const labels = [];
  const add = (kind, text) => {
    labels.push(create('span', { className: `label label-${kind}` }, text));
  };
  if (isError) add('error', t('error'));
  if (multiple.length) add('multiple', `${t('multipleMarks')} ${multiple.length}`);
  if (blank.length) add('blank', `${t('blank')} ${blank.length}`);
  return labels;
}
