export function Logo({ size = 22 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 32 32" aria-hidden>
      <path d="M4 6h6.2L16 19.5 21.8 6H28L18.6 26h-5.2z" fill="var(--accent)" />
    </svg>
  );
}
