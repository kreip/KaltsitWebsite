/**
 * Who says a line, for «check the gender»: an operator's name with the
 * gender the game's files state (♀ / ♂). Each place is translated on its own
 * (пункт 27), so a line both genders say is checked by its own speaker.
 */
import { Mars, Venus } from "lucide-react";
import type React from "react";
import type { TypedT } from "#/lib/i18n/messages";
import { Hint } from "./Hint";
import type { messages } from "./translators.messages";

type T = TypedT<typeof messages>;

/** ♀ or ♂, the word on hover; nothing for a gender not known. */
export function GenderSign({ gender, t }: { gender: string | null; t: T }): React.ReactElement | null {
    if (gender !== "f" && gender !== "m") return null;
    const words = t("gender.sign", { gender });
    const Sign = gender === "f" ? Venus : Mars;
    return (
        <Hint text={words}>
            <span className="ms-1 inline-flex align-middle text-muted-foreground">
                <Sign className="size-3.5" aria-hidden="true" />
                <span className="sr-only">{words}</span>
            </span>
        </Hint>
    );
}

/** The speaker cell's name: the Russian, the English under it, the gender's sign after. */
export function SpeakerName({ en, ru, gender, t }: { en: string; ru: string | null; gender: string | null; t: T }): React.ReactElement {
    const own = ru && ru !== en ? ru : null;
    return (
        <span className="flex flex-col">
            <span className="font-medium">
                {own ?? en}
                <GenderSign gender={gender} t={t} />
            </span>
            {own ? <span className="text-muted-foreground text-xs">{en}</span> : null}
        </span>
    );
}
