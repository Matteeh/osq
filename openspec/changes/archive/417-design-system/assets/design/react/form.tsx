import type {
  InputHTMLAttributes,
  ReactNode,
  SelectHTMLAttributes,
  TextareaHTMLAttributes,
} from 'react';
import { useId } from 'react';
import { cx } from './basics.js';

interface FieldText {
  label: string;
  note?: string;
  error?: string;
}

interface FieldProps {
  id: string;
  'aria-invalid'?: true;
  'aria-describedby'?: string;
}

/** What Field sets itself, so a screen cannot pass it and lose the label or the note. */
type Owned = keyof FieldProps;

/** Label, control and note. The note is read as a description, not as part of the name. */
function Field({
  label,
  note,
  error,
  control,
}: FieldText & { control: (props: FieldProps) => ReactNode }) {
  const id = useId();
  const text = error ?? note;
  return (
    <div className="osq-field">
      <label htmlFor={id}>{label}</label>
      {control({
        id,
        'aria-invalid': error ? true : undefined,
        'aria-describedby': text ? `${id}-note` : undefined,
      })}
      {text && (
        <span id={`${id}-note`} className={cx('osq-note', error && 'bad')}>
          {text}
        </span>
      )}
    </div>
  );
}

export function TextField({
  label,
  note,
  error,
  ...rest
}: FieldText & Omit<InputHTMLAttributes<HTMLInputElement>, Owned>) {
  return (
    <Field
      {...{ label, note, error }}
      control={(props) => <input type="text" {...rest} {...props} />}
    />
  );
}

export function TextArea({
  label,
  note,
  error,
  ...rest
}: FieldText & Omit<TextareaHTMLAttributes<HTMLTextAreaElement>, Owned>) {
  return (
    <Field {...{ label, note, error }} control={(props) => <textarea {...rest} {...props} />} />
  );
}

type SelectProps = FieldText &
  Omit<SelectHTMLAttributes<HTMLSelectElement>, Owned> & { options: readonly string[] };

export function SelectField({ label, note, error, options, ...rest }: SelectProps) {
  return (
    <Field
      {...{ label, note, error }}
      control={(props) => (
        <select {...rest} {...props}>
          {options.map((option) => (
            <option key={option}>{option}</option>
          ))}
        </select>
      )}
    />
  );
}

interface SegmentedProps<T extends string> {
  label: string;
  options: readonly { id: T; label: string }[];
  value: T;
  onChange: (id: T) => void;
  fill?: boolean;
}

/** Pick exactly one of a few. Real radio buttons, so the arrow keys work. */
export function Segmented<T extends string>({
  label,
  options,
  value,
  onChange,
  fill,
}: SegmentedProps<T>) {
  const name = useId();
  return (
    <div className={cx('osq-seg', fill && 'fill')} role="radiogroup" aria-label={label}>
      {options.map((option) => (
        <label key={option.id}>
          <input
            type="radio"
            name={name}
            checked={option.id === value}
            onChange={() => onChange(option.id)}
          />
          {option.label}
        </label>
      ))}
    </div>
  );
}

/** Pick any number of these, one Chip each. Without `on`, it is a plain button that opens a thing. */
export function Chip({
  on,
  onClick,
  children,
}: { on?: boolean; onClick: () => void; children: ReactNode }) {
  return (
    <button type="button" className="osq-chip" aria-pressed={on} onClick={onClick}>
      {children}
    </button>
  );
}
