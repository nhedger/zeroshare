export interface Question {
    /**
     * What's asked, such as "Delete this share for good? Its files can't be recovered." Up to its
     * first question mark it's the modal's title, and the rest the explanation under it.
     */
    message: string;
    /** The button that goes ahead, such as "Delete". */
    action: string;
    /** Whether going ahead destroys something, which turns the button red. */
    danger?: boolean;
}

export interface Asked extends Question {
    answer: (confirmed: boolean) => void;
}

let asker: ((question: Asked) => void) | null = null;

/** Lets the confirm modal take the questions; `null` once it's gone. */
export function setAsker(ask: typeof asker): void {
    asker = ask;
}

/** Asks in a modal before doing something that can't be taken back, and resolves to whether to go ahead. */
export function confirmAction(question: Question): Promise<boolean> {
    return new Promise((answer) => {
        if (asker) {
            asker({ ...question, answer });
        } else {
            answer(window.confirm(question.message));
        }
    });
}

/** Splits "Question? Explanation." at its first question mark; a message without one is all title. */
export function splitQuestion(message: string): { title: string; details: string | null } {
    const end = message.search(/[?？]\s/);
    if (end === -1) {
        return { title: message, details: null };
    }

    return { title: message.slice(0, end + 1).trim(), details: message.slice(end + 1).trim() || null };
}
