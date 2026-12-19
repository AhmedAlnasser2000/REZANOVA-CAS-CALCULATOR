// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GuideArticle } from '../../../types/calculator';
import { example, section } from './builders';

export const integrationArticles: GuideArticle[] = [
  {
    id:'integrate', domainId:'integrals', title:'Enter an indefinite integral',
    summary:'Choose New Integration. Enter one integral with its differential and press Integrate.',
    sections:[
      { ...section('input','Which variable changes?',
        'Type the integrand and choose Insert Integral to wrap it. If you select part of the expression first, the template wraps that selection. Complete the differential, for example dx. Example loads a rational integral. Integrate starts a run and Restart replaces a running request.',
        'An indefinite integral asks for a function whose derivative is the integrand. The differential names the variable. Two primitives can differ by a constant on a connected interval.'), diagram:'slope', keywords:['antiderivative','∫','\\int'] },
      section('scope','What forms can I use?',
        'Use a rational expression in the integration variable, possibly with one supported exponential family. A rational expression is a quotient of polynomials. An exponential generator lets the method treat compatible exponential terms together. Independent families can fall outside its scope.',
        'Use one indefinite integral. Definite bounds, nested integrals and arbitrary trigonometric inputs are outside this method. A refusal says nothing about whether a primitive exists.'),
    ],
    examples:[example('power','Reverse the power rule',{kind:'integration',source:'\\int x^2\\,dx'},
      'Look for a power whose derivative contains x².', ['Increase the exponent by one.', 'Divide by the new exponent to cancel the factor introduced by differentiation.'],
      'A primitive is x³/3. Differentiating gives x². Adding any constant keeps that derivative.')],
    relatedArticleIds:['primitive','derivation','integration-help'],
  },
  {
    id:'primitive', domainId:'integrals', title:'Read a verified primitive',
    summary:'Look at the check status before using the expression. Open Conditions and Verification details to see its scope.',
    sections:[
      section('local','Why are there complex logarithms?',
        'A real rational function can have nonreal poles. The formal local complex primitive can use logarithms of complex factors. Near a regular point, choosing a different branch changes the constant locally. Do not extend the expression across a singularity without checking its domain.',
        'A compact sum can range over distinct polynomial roots. Read the definition, modulus and argument together. Show full formula expands the presentation when available. Show compact formula restores the short form. The roots have no implied order.'),
      section('check','What does the check establish?',
        'Wait through Not checked yet. A successful check establishes the derivative identity under the listed conditions. A checked non-elementarity conclusion means there is no elementary primitive in the stated setting. This differs from an unsupported input or an interrupted verification.',
        'Inspect original restrictions even after cancellation. If the original denominator vanishes at a point, canceling a factor cannot make the input defined there.'),
    ],
    examples:[example('rational','Recognize the same derivative',{kind:'integration',source:'\\int \\frac{1}{x^2+1}\\,dx'},
      'A familiar real primitive is arctan(x). Compare its derivative with the checked logarithmic form.',
      ['Run the integral and wait for verification.', 'Inspect the terms and the conditions. Look for the roots of the denominator.'],
      'The denominator has roots i and −i. A logarithmic representation can have the same derivative as arctan(x) on the real line.')],
    relatedArticleIds:['integrate','complex','derivation'],
  },
  {
    id:'derivation', domainId:'integrals', title:'Save, reopen and verify a derivation',
    summary:'Use Export derivation after verification to keep the problem and its evidence in a JSON file.',
    sections:[
      section('export','What do I need to keep?',
        'Copy LaTeX transfers a formula. Copy conclusion transfers a negative conclusion. For a recheckable record wait for the saved file to be prepared, then choose Export derivation. Keep this file separately from the local input draft.'),
      section('verify','Check the right problem',
        'Open saved problem reads a saved file. Verify against current problem compares it with your present input. Check the differential and the original restrictions if the file does not match. Use a complete unedited export. Files over 16 MiB are refused.',
        'If you edited the input while reading the result, compare the displayed earlier request before copying or exporting. Run again for the current input.'),
    ],
    examples:[example('non-elementary','A verified negative conclusion',{kind:'integration',source:'\\int e^{x^2}\\,dx'},
      'Predict whether reversing the chain rule directly will work. The derivative of x² would contribute a factor of 2x.',
      ['Run Integrate. Wait for Verified non-elementary.', 'Read Verification details and use Copy conclusion or Export derivation to keep the evidence.'],
      'There is no elementary antiderivative in the stated setting. The missing factor alone does not prove this. The continuous real integrand still has a primitive, for example the area accumulated from zero to x.')],
    relatedArticleIds:['primitive','integration-help','history'],
  },
  {
    id:'integration-help', domainId:'help', title:'Fix an Integration request',
    summary:'Check the integral sign, differential, mathematical form and verification status.',
    sections:[
      section('syntax','An explicit indefinite integral is required',
        'If you entered only the integrand, choose Insert Integral and fill in the variable after d. Remove bounds only if you intend to ask for an indefinite integral. For Unsupported structure, check the supported families. For example, a sine integral is outside the rational input form.'),
      section('limits','Execution limit reached',
        'Open Advanced execution limits. Work and Cumulative allocation count activity and require finite integers. A stopped run or a limit is inconclusive. If you see Not checked, repeat the run and allow the verification stage to finish.'),
      section('verification','Verification failed',
        'A withdrawn answer cannot be used as evidence. Check the original input and any imported file. If export is unavailable, keep the input and the status message. Reopen a known good derivation to compare.'),
    ],
    examples:[example('independent','When the method cannot decide',{kind:'integration',source:'\\int e^x+e^{x^2}\\,dx'},
      'This sum combines two independent exponential families.',
      ['Run Integrate and read Unsupported structure.', 'Try each term in a separate integral. Compare the two outcomes with the original message.'],
      'The method refuses the combination. This message makes no claim about existence. Compare the checked conclusion for the second term in Save, reopen and verify a derivation.')],
    relatedArticleIds:['integrate','derivation'],
  },
];
