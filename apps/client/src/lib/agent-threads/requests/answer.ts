export type Answer =
  | { readonly answer: 'allow' }
  | { readonly answer: 'allow_for_session'; readonly rule: number }
  | { readonly answer: 'deny'; readonly message: string }
  | { readonly answer: 'choose'; readonly answers: readonly (readonly [string, string])[] };
