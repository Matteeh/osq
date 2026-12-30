import { Component, type ReactNode } from 'react';
import { Button } from '../../../design/react/basics.js';

interface ScreenGuardProps {
  /** What the screen draws. The screen gets another try each time this is read again. */
  readonly documents: unknown;
  /** Read the documents again. */
  readonly onRetry: () => void;
  readonly children: ReactNode;
}

interface ScreenGuardState {
  readonly problem: string | null;
}

/**
 * Keeps one broken screen from taking the menu and every other screen with it.
 * React only offers this as a class.
 *
 * @scenario web-inspection: A screen that breaks
 * @adr 020
 */
export class ScreenGuard extends Component<ScreenGuardProps, ScreenGuardState> {
  override state: ScreenGuardState = { problem: null };

  static getDerivedStateFromError(error: unknown): ScreenGuardState {
    return { problem: error instanceof Error ? error.message : String(error) };
  }

  override componentDidUpdate(previous: ScreenGuardProps): void {
    if (this.state.problem !== null && previous.documents !== this.props.documents) {
      this.setState({ problem: null });
    }
  }

  override render(): ReactNode {
    const { problem } = this.state;
    if (problem === null) return this.props.children;
    return (
      <div className="osq-stack" role="alert">
        <h2 className="osq-heading">This screen could not be shown</h2>
        <p className="osq-text">The rest of osq still works. The error was:</p>
        <pre className="osq-raw code">{problem}</pre>
        <div className="osq-row">
          <Button onClick={this.props.onRetry}>Try again</Button>
        </div>
      </div>
    );
  }
}
