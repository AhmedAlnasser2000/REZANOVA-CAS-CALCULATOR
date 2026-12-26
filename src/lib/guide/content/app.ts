// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GuideArticle } from '../../../types/calculator';
import { deeper, example, section, why } from './builders';

export const appArticles: GuideArticle[] = [
  {
    id: 'welcome', domainId: 'start', title: 'Find your way around REZANOVA',
    summary: 'Start in Equation. Press + for a new tab, and the three lines beside it for Guide, History and Settings.',
    sections: [
      section('tabs', 'Choose a workspace',
        'Press + beside the tabs for a new tab, or press Ctrl+K (Cmd+K on macOS) from anywhere, even inside an expression. Choose Equation to solve, Graphing to plot, Integration for an indefinite integral or Notebook to keep a document. The arrow keys and Enter choose too, and Escape closes the list.',
        'The three lines beside + hold the rest: Guide, History, Settings, the workspaces being rebuilt, and Support REZANOVA, which opens the project’s Patreon page in your browser.',
        'Each new computing tab has its own inputs. Switch tabs to compare work: with the keyboard, the left and right arrow keys, Home and End move along the tabs, and Enter opens one. A tab carries its workspace’s icon and name, and a number from the second one on, such as Graphing 2. The tab actions, under … on the open tab or a right-click on any tab, rename a computing tab, close it or close others. Read the warning before closing a tab with active work. Tabs are a working space, not an archive.'),
      { ...section('phone', 'On a phone',
        'A phone has one title bar in place of the tabs. Touch the name in it for the list of open tabs. Each shows its first formula, × closes it, and the lines below rename the open tab or close the others. Menus come up from the bottom of the screen. Touch beside a menu to close it.',
        'Settings has a list at the top, Settings section, in place of the names at the side. In History the days are in Date range. On its side, a phone puts Graphing’s own buttons in the title bar.'),
        keywords: ['phone', 'title bar', 'open tabs'] },
      section('guide', 'Read, try and return',
        'Choose Guide in the menu behind the three lines. Search by a task, typed symbol or message. Bookmark an article to keep it on this device. Back retraces links. Home returns to both reading paths, Use REZANOVA and Explore Mathematics. Clear reading data removes your Guide bookmarks and position independently of History.',
        'Copy Input copies mathematical source. For several Math rows, paste one line into each field. For declarations, use the keyword to select the row type, then fill its main, where or meaning fields separately. Open in New Tab sets the rows up for you. Choose Solve or Integrate there. A graph begins drawing when opened. Return to the Guide tab to pick up where you left off. To find out what a message means, type it into the Guide’s search. Symbols lists every symbol by what it is for: how it looks, what it means, what you type for it and the keyboard page that has its key. Choose a group at the left to go to it, or type in Find a symbol. A row opens the article that explains the symbol.',
        'Some graph examples show a picture of what Graphing draws for them, made ahead of time, so reading starts no computation. One, the moving parabola in A family of parabolas, also has Try it here to try it in the article. Nothing changed there is saved.'),
      section('availability', 'Unavailable: being rebuilt',
        'Calculate, Table, Matrix, Vector, Trigonometry, Geometry and Statistics cannot be opened yet. Some notation also appears on the keyboard. Use the documentation for the workspace you are actually working in to check what it can evaluate.'),
    ], examples: [], relatedArticleIds: ['keyboard', 'algebra-new-equation', 'graph', 'integrate', 'write', 'history'],
  },
  {
    id: 'keyboard', domainId: 'input', title: 'Type on a phone or keyboard',
    summary: 'On a phone, touch a math field to open its keyboard. Hold a marked key for variants. Hold the field to select.',
    sections: [
      section('touch', 'Where are the extra keys?',
        'Touch a math field to place the cursor. The math keyboard opens with it. Tap anywhere outside the field and the keyboard to close it. Where the field shows a keyboard icon, the icon opens and closes it too. Start on 123 for digits, fractions, powers and relations. Choose f(x) for functions, abc for letters or αβγ for Greek names. Available keys depend on the workspace.',
        'Hold a key with a corner symbol for more. Slide to the desired variant. If the tip disappears after the first long press, the extra choices still work.',
        'Sweep along a long expression to reach the part outside the field. A sweep only scrolls. To select, hold your finger on the field until a small bar appears above it, then drag. The bar offers Cut, Copy, Paste and Select all. With nothing selected it offers Paste and Select all.'),
      section('desktop', 'Move through a formula',
        'Fill the highlighted slot in a power or fraction. Use arrow keys to move between slots and back to the main line. To type a term after an exponent, move right out of the superscript first. Check the displayed structure after pasting.',
        'In Equation, Enter solves and Shift+Enter inserts another row. The + Add row button is available on touch screens. Other pages have their own controls. Open Settings with Ctrl+, or from the menu behind the three lines. The menu button at the right end of a math field opens the editor’s own menu of insertions and edits. Some of what it inserts, such as a matrix, is not accepted by every workspace, and the page then reports a problem with the row.'),
      section('phone-functions', 'Find a function on a small screen',
        'On the Equation keyboard look for inverse, hyperbolic and reciprocal trigonometric functions, exp, the multiplication dot, imaginary unit and degree sign. Check the rendered symbol before continuing. For named functions use the function key so a string of letters is not mistaken for a product.'),
      deeper('slots', 'How the cursor changes the expression',
        'Inside the exponent of x² another digit changes the exponent. Move out of the slot before adding a term. For a fraction, leaving just the numerator can put you in the denominator. Check the cursor relative to the fraction bar. Use the left and right keys to inspect a suspected grouping error.'),
    ], examples: [], relatedArticleIds: ['notation', 'declarations', 'settings'],
  },
  {
    id: 'notation', domainId: 'input', title: 'Read and enter mathematical notation',
    summary: 'Type in a math field or use a template. Check the rendered grouping before you run the problem.',
    sections: [
      { ...section('grouping', 'What belongs in the denominator?',
        'Type x^2 for a square. In a fraction, place the entire denominator in the lower slot. For a quotient such as 1/(x+1), parentheses keep the sum together. Use a multiplication sign when adjacent letters could suggest a name.',
        'Math input accepts structured notation. LaTeX source such as \\frac{1}{2} represents a fraction and \\sqrt{x} a square root. Copy Input supplies the source of the example. Do not paste prose or a whole document into an expression field.'), keywords:['fraction', 'square root', 'divide', 'exponent', 'parentheses'] },
      section('functions', 'Names, numbers and functions',
        'Use parentheses for a function argument, for example sin(x+1). Compare sin(x)+1, where the addition is outside. In Equation a finite decimal such as 0.5 denotes an exact rational number. Check Names for constants such as e and i and use declarations to remove ambiguity.',
        'In Equation, plain log means natural logarithm. Use the base-10 key for log₁₀. Available names include sin, cos, tan, cot, sec, csc, arcsin, arccos, arctan, sinh, cosh, tanh, exp, ln, lg and lb. Use one argument. A recognized function can still occur in a problem the solver cannot decide.',
        'The Symbols page of this Guide shows what to type for each symbol. A key can be useful for writing in Notebook even when a solver has no method for that input. Graphing can plot a bare expression in x. Equation expects a relation. Integration needs an integral sign and differential.'),
      section('powers', 'Roots, powers and signs',
        'Write (−x)² to square the negative quantity. In −x² the minus applies after squaring. For a power of a power group the first power explicitly. The principal square root of x² is |x| over the reals.',
        'Write a subscript for a label and a superscript for a power. A label such as the s in Iₛ helps distinguish a name from a product. Check Readings before relying on the interpretation. A subscript involving an operation may be refused.'),
      section('scale', 'Percentages and angle units',
        'A percent sign divides its operand by 100. Group a sum first if the percentage applies to the whole quantity. An angle in degrees, minutes and seconds uses 60 minutes per degree and 60 seconds per minute. The reader converts degrees to radians for trigonometric evaluation.'),
      section('angles', 'Which angle and which logarithm?',
        'Use radians for sin(x) and attach ° to a grouped angle when entering degrees. The inverse function arcsin returns an angle. The reciprocal csc is 1/sin and is undefined at zeros of sine. Use parentheses to separate a function value from a power of its argument.',
        'Use ln for the natural logarithm, lg for base ten and lb for base two. A logarithm over the reals needs a positive argument. Use the base key to keep the base separate from the argument.'),
      why('scope', 'What a fraction bar groups', '\\frac{1}{x+1}\\ne\\frac{1}{x}+1\\quad(x=1)',
        'At x = 1 the first expression gives one half. The second gives two. Even the exclusions differ. The first denominator vanishes at −1, the second at zero.'),
      deeper('decimal', 'Why a finite decimal can be exact',
        'Each decimal place is a power of ten. The typed number 0.125 means 125/1000, which reduces to 1/8. In contrast, digits copied from an approximate result may already have been rounded. Re-entering them cannot restore discarded information.'),
    ], examples: [
      example('fraction','Put the sum under the bar',{kind:'equation',rows:['\\frac{1}{x+1}=0.5']},
        'Treat 0.5 as one half.', ['Exclude x = −1.', 'Multiply by 2(x + 1) to obtain 2 = x + 1.'],
        'The solution is x = 1. Substitution gives 1/2.', ['x = 1']),
    ], relatedArticleIds: ['keyboard', 'declarations', 'equation-families', 'integrate'],
  },
  {
    id: 'offline', domainId: 'start', title: 'Install and work offline',
    summary: 'Visit the web app online first. Check the Offline status under Settings → General before disconnecting.',
    sections: [
      section('install', 'Prepare this device',
        'Press the three lines beside the tabs and choose Install as app where available. Follow the browser prompt or the device instructions. Installation and readiness are separate. Check the cached version and storage status. A device that has never loaded the app needs a connection first.',
        'The manual, diagrams and calculations run locally once the application files are ready. The desktop app runs locally too. External references require a connection.'),
      section('updates', 'Updates and missing data',
        'When an update is ready, preserve your work before reloading. If offline loading fails, reconnect, reopen the app in the same browser profile and recheck the Offline row. Private browsing, denied storage and clearing site data can remove saved material.',
        'An installed app is not a backup. Keep exported copies of important documents and derivations outside the browser. If Guide cannot save bookmarks, you can still read and bookmark during this session.'),
    ], examples: [], relatedArticleIds: ['library', 'derivation', 'history'],
  },
];
