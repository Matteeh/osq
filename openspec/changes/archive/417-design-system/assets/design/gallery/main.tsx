import { createRoot } from 'react-dom/client';
import '../index.css';
import './gallery.css';
import { Gallery } from './gallery.js';

createRoot(document.getElementById('root') as HTMLElement).render(<Gallery />);
