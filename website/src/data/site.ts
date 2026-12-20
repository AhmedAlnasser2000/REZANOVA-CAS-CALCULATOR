// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

export type Locale = 'en' | 'ar';
export const repository = 'https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR';
export const links = {
  repository,
  documentation: `${repository}#readme`,
  releases: `${repository}/releases`,
  issues: `${repository}/issues`,
  license: `${repository}/blob/main/LICENSE`,
};
export const calculatorUrl = import.meta.env.PUBLIC_CALCULATOR_URL || 'https://rezanova-cas.com';
export const calculatorReady = import.meta.env.PUBLIC_CALCULATOR_READY !== 'false';
export const content = {
  en: {
    title: 'REZANOVA CAS · Open-source computer algebra system',
    description:
      'Explore REZANOVA CAS, an open-source computer algebra system for symbolic equations, graphing, integration and mathematical notebooks in your browser.',
    navLabel: 'Main navigation',
    skip: 'Skip to content',
    explore: 'Explore',
    docs: 'Documentation',
    otherLanguage: 'العربية',
    eyebrow: 'Open-source mathematics',
    headline: ['A little curiosity.', 'A world of mathematics.'],
    introduction:
      'Solve equations, explore graphs and check integrals with REZANOVA CAS.',
    open: 'Open in browser',
    preview: 'Preview software',
    issues: 'Known limits',
    scroll: 'Set sail',
    waveLabel: 'The waves, as a graph',
    footerLicense: 'Open source · Apache-2.0',
    motto: 'Curiosity computes.',
    close: 'Close',
    launchTitle: 'Open REZANOVA in your browser',
    launchBody:
      'After your first visit REZANOVA also works offline, and Install as app in its Menu opens it like an app. Your browser work stays in this browser and does not sync with the desktop app.',
    launchPending:
      'The browser address is not configured for this build of the website. Follow the project on GitHub in the meantime.',
    launchContinue: 'Continue to REZANOVA',
    back: 'Back to the coast',
    detailsLink: 'Capabilities and known limits',
    detailsTitle: 'A little clarity, too.',
    detailsIntro: 'What REZANOVA can do today, and where its boundaries are.',
    limitsTitle: 'Know the boundaries',
    limits: [
      [
        'Reading a result',
        'Equation and Integration can show a preview during verification. Check the final status, assumptions and conditions before using a result. A resource limit leaves the question open.',
      ],
      [
        'Phones and small screens',
        'REZANOVA works on phones from 360 px wide (on iPhone, from the iPhone X), with pinch and drag in Graphing. Notebook still works best on a larger screen, and some workspaces show more at a time on a desktop.',
      ],
      [
        'Browser first, for now',
        'The browser version runs the current engines. The last downloadable Linux packages (v0.3.0) still contain the old engines, so this site points to the browser until the next release.',
      ],
      [
        'Browser storage',
        'Browser work is stored locally in that browser. Clearing site data can remove it; installing the app asks the browser to keep it. There is no automatic desktop-to-browser sync.',
      ],
      [
        'Workspaces being rebuilt',
        'Calculate, Table, Matrix, Vector, Trigonometry, Geometry and Statistics are unavailable while being rebuilt.',
      ],
    ],
    roadmapTitle: 'Follow development',
    roadmapBody:
      'The source repository records changes to the solvers, the app and Guide. Check the release notes for what ships in each package.',
    sourceNote:
      'Capability descriptions are based on the project repository. See its documentation and issue tracker for technical details.',
    report: 'View or report an issue',
    releases: 'Release notes',
  },
  ar: {
    title: 'REZANOVA CAS · نظام جبر حاسوبي مفتوح المصدر',
    description:
      'استكشف REZANOVA CAS، نظام جبر حاسوبي مفتوح المصدر لحل المعادلات رمزيًا ورسم الدوال وحساب التكاملات وكتابة الدفاتر الرياضية في المتصفح.',
    navLabel: 'التنقل الرئيسي',
    skip: 'انتقل إلى المحتوى',
    explore: 'استكشف',
    docs: 'التوثيق',
    otherLanguage: 'English',
    eyebrow: 'رياضيات مفتوحة المصدر',
    headline: ['قليل من الفضول.', 'عالم من الرياضيات.'],
    introduction: 'حلّ المعادلات واستكشف الرسوم البيانية وتحقّق من التكاملات مع REZANOVA CAS.',
    open: 'افتح في المتصفح',
    preview: 'نسخة تجريبية',
    issues: 'الحدود المعروفة',
    scroll: 'أبحِر',
    waveLabel: 'الأمواج على هيئة رسم بياني',
    footerLicense: 'مفتوح المصدر · Apache-2.0',
    motto: 'الفضول يفتح الآفاق.',
    close: 'إغلاق',
    launchTitle: 'افتح REZANOVA في متصفحك',
    launchBody:
      'بعد الزيارة الأولى يمكنك العمل دون اتصال وتثبيت التطبيق من القائمة إذا كان المتصفح يدعم ذلك. تُحفظ أعمالك في هذا المتصفح ولا تتزامن مع تطبيق الحاسوب.',
    launchPending: 'لم يُضبط عنوان المتصفح في هذه النسخة من الموقع. يمكنك في هذه الأثناء متابعة المشروع على GitHub.',
    launchContinue: 'متابعة إلى REZANOVA',
    back: 'العودة إلى الساحل',
    detailsLink: 'الإمكانات والحدود المعروفة',
    detailsTitle: 'وقليل من الوضوح أيضًا.',
    detailsIntro: 'ما تقدمه REZANOVA اليوم، وأين تقع حدودها.',
    limitsTitle: 'تعرّف على الحدود',
    limits: [
      [
        'قراءة النتيجة',
        'قد تظهر معاينة في المعادلات والتكامل أثناء التحقق. راجع الحالة النهائية والافتراضات والشروط قبل استخدام النتيجة. بلوغ حد الموارد يترك المسألة دون حسم.',
      ],
      [
        'الهواتف والشاشات الصغيرة',
        'يمكنك التكبير والسحب بإصبعك في الرسم البياني. تتسع الشاشة الكبيرة لمزيد من التفاصيل، خصوصًا في الدفتر.',
      ],
      [
        'المتصفح أولًا في الوقت الحالي',
        'تعمل نسخة المتصفح بالمحركات الحالية. أما آخر حزم لينكس القابلة للتنزيل (v0.3.0) فما زالت تحتوي المحركات القديمة، لذلك يشير هذا الموقع إلى المتصفح حتى الإصدار القادم.',
      ],
      [
        'الحفظ في المتصفح',
        'تُحفظ الأعمال محليًا في المتصفح المستخدم، وقد يؤدي مسح بيانات الموقع إلى حذفها. لا توجد مزامنة تلقائية مع تطبيق الحاسوب.',
      ],
      [
        'مساحات عمل قيد إعادة البناء',
        'مساحات الحساب والجداول والمصفوفات والمتجهات والمثلثات والهندسة والإحصاء غير متاحة حاليًا ويجري العمل على إعادة بنائها.',
      ],
    ],
    roadmapTitle: 'تابع التطوير',
    roadmapBody:
      'يوثّق المستودع التغييرات في المحركات والتطبيق والدليل. راجع ملاحظات الإصدارات لمعرفة ما تتضمنه كل حزمة.',
    sourceNote: 'تستند أوصاف الإمكانات إلى مستودع المشروع. راجع التوثيق وسجل المشكلات للاطلاع على التفاصيل التقنية.',
    report: 'عرض مشكلة أو الإبلاغ عنها',
    releases: 'ملاحظات الإصدارات',
  },
};
