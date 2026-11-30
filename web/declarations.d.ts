declare module 'sonner';

// Static image imports. Next.js normally provides these through the generated
// next-env.d.ts, which is git-ignored and therefore missing when CI runs `tsc`.
declare module '*.png' {
  const content: import('next/image').StaticImageData;
  export default content;
}
declare module '*.jpg' {
  const content: import('next/image').StaticImageData;
  export default content;
}
declare module '*.jpeg' {
  const content: import('next/image').StaticImageData;
  export default content;
}
declare module '*.webp' {
  const content: import('next/image').StaticImageData;
  export default content;
}
declare module '*.svg' {
  const content: import('next/image').StaticImageData;
  export default content;
}
