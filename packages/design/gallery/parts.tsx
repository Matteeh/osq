import type { ReactNode } from 'react';

export const Section = ({
  title,
  note,
  children,
}: { title: string; note?: string; children: ReactNode }) => (
  <section>
    <h2 className="osq-heading">{title}</h2>
    {note && <p className="osq-note">{note}</p>}
    {children}
  </section>
);
export const Case = ({ name, children }: { name: string; children: ReactNode }) => (
  <div className="case">
    <span className="osq-note">{name}</span>
    <div>{children}</div>
  </div>
);
