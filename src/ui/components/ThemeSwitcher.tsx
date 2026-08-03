import { Button, ButtonGroup } from "@heroui/react";
import { useTranslation } from "react-i18next";
import { type ThemeMode, type ThemeName, useInklineTheme } from "../theme/theme";

const themeNameLabelKeys = {
  default: "theme.name.default",
  inkline: "theme.name.inkline",
} as const satisfies Record<ThemeName, string>;

const themeModeLabelKeys = {
  system: "theme.mode.system",
  light: "theme.mode.light",
  dark: "theme.mode.dark",
} as const satisfies Record<ThemeMode, string>;

export function ThemeSwitcher() {
  const { t } = useTranslation();
  const {
    resolvedColorMode,
    setThemeMode,
    setThemeName,
    themeMode,
    themeModes,
    themeName,
    themeNames,
  } = useInklineTheme();

  return (
    <>
      <fieldset className="control-group">
        <legend className="sr-only">{t("theme.name.label")}</legend>
        <ButtonGroup aria-label={t("theme.name.label")} size="sm" variant="tertiary">
          {themeNames.map((name, index) => (
            <Button
              className="control-button"
              data-active={themeName === name}
              key={name}
              onPress={() => setThemeName(name)}
            >
              {index > 0 ? <ButtonGroup.Separator /> : null}
              {t(themeNameLabelKeys[name])}
            </Button>
          ))}
        </ButtonGroup>
      </fieldset>
      <fieldset className="control-group">
        <legend className="sr-only">{t("theme.mode.label")}</legend>
        <ButtonGroup aria-label={t("theme.mode.label")} size="sm" variant="tertiary">
          {themeModes.map((mode, index) => (
            <Button
              aria-label={
                mode === "system"
                  ? t("theme.mode.systemWithResolved", {
                      mode: t(themeModeLabelKeys[resolvedColorMode]),
                    })
                  : undefined
              }
              className="control-button"
              data-active={themeMode === mode}
              key={mode}
              onPress={() => setThemeMode(mode)}
            >
              {index > 0 ? <ButtonGroup.Separator /> : null}
              {t(themeModeLabelKeys[mode])}
            </Button>
          ))}
        </ButtonGroup>
      </fieldset>
    </>
  );
}
