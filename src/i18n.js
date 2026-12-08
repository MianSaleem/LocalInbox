// import fs from 'fs';
import { derived, writable } from 'svelte/store';
import translations from './Locale/translations';

export const locale = writable('en');
export const locales = Object.keys(translations);

function translate(locale, key, vars) {
  if (!key) throw new Error('no key provided to $_()');
  if (!locale) {
    // @ts-ignore
    if (import.meta.env.DEV) {
      throw new Error(`No translation for locale "${locale}"`);
    }
    locale = 'en';
  }

  let text = translations[locale][key];

  if (!text) {
    // @ts-ignore
    if (import.meta.env.DEV) {
      // writeToLangFile(locale, key);
      console.log('No translation found.', locale, key);
    }
    Object.keys(vars).map(k => {
      const regex = new RegExp(`{{${k}}}`, 'g');
      text = key.replace(regex, vars[k]);
    });
    return text || key;
  }

  Object.keys(vars).map(k => {
    const regex = new RegExp(`{{${k}}}`, 'g');
    text = text.replace(regex, vars[k]);
  });

  return text;
}

export const _ = derived(
  locale,
  $locale =>
    (key, vars = {}) =>
      translate($locale, key, vars)
);

// function writeToLangFile(locale: string, key: string) {
//   const filePath = `../src/Locale/${locale}.json`;
//   fs.readFile(filePath, 'utf8', (err, jsonString) => {
//     if (err) {
//       console.log('Error reading file:', err);
//       return;
//     }
//     try {
//       const lang = JSON.parse(jsonString);
//       lang[key] = key;
//       fs.writeFile(filePath, JSON.stringify(lang), err => {
//         if (err) console.log('Error writing file:', err);
//       });
//     } catch (err) {
//       console.log('Error parsing JSON string:', err);
//     }
//   });
// }
