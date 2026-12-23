import { SVGAttributes } from 'react';

export default function AppLogoIcon(props: SVGAttributes<SVGElement>) {
    return (
        <svg {...props} viewBox="0 0 44 44" fill="none" strokeLinecap="round" strokeLinejoin="round">
            <path d="M9 37H35" stroke="#ffe169" strokeWidth="6" />
            <path d="M11 9 22 31 33 9" stroke="currentColor" strokeWidth="5.5" />
        </svg>
    );
}
