# PagesThemeRequestThemeMotion

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**level** | Option<**String**> | none turns every effect off; visitors who prefer reduced motion always get none. | [optional]
**reveal** | Option<[**models::PagesThemeRequestThemeMotionReveal**](pages_theme_request_theme_motion_reveal.md)> |  | [optional]
**progress_bar** | Option<**bool**> | A thin bar at the top that fills as the visitor scrolls. | [optional]
**progress** | Option<[**models::PagesThemeRequestThemeMotionProgress**](pages_theme_request_theme_motion_progress.md)> |  | [optional]
**intro** | Option<**String**> | A skippable opening: the avatar (logo) or the display name, once per visit. | [optional]
**intro_skip** | Option<**String**> | The skip control: a themed pill button, a plain text link, or none (tapping anywhere or any key still skips). | [optional]
**intro_skip_label** | Option<**String**> |  | [optional]
**intro_skip_position** | Option<**String**> |  | [optional]
**intro_duration_ms** | Option<**i32**> | How long the intro shows before fading out. | [optional]
**intro_repeat** | Option<**String**> | session: once per visit; always: on every page load. | [optional]
**intro_style** | Option<[**models::PagesThemeRequestThemeMotionIntroStyle**](pages_theme_request_theme_motion_introStyle.md)> |  | [optional]
**cursor** | Option<**String**> | Desktop only; the system cursor stays usable. | [optional]
**cursor_emoji** | Option<**String**> |  | [optional]
**cursor_style** | Option<[**models::PagesThemeRequestThemeMotionCursorStyle**](pages_theme_request_theme_motion_cursorStyle.md)> |  | [optional]
**cursor_trail** | Option<**bool**> | Fading dots behind the pointer; full level only. | [optional]
**trail** | Option<[**models::PagesThemeRequestThemeMotionTrail**](pages_theme_request_theme_motion_trail.md)> |  | [optional]
**effects** | Option<**bool**> | Global switch for effects (page defaults and every block style.effects); false turns them all off. | [optional]
**effects_preset** | Option<**String**> | A ready-made set of effects for the whole page (avatar, name, buttons, cards…). A block's own style.effects for a target wins there. | [optional]
**effects_defaults** | Option<[**models::PagesThemeRequestThemeMotionEffectsDefaults**](pages_theme_request_theme_motion_effectsDefaults.md)> |  | [optional]
**effects_intensity** | Option<**f64**> | Multiplies every effect's intensity; 0 turns them off. | [optional]
**effects_speed** | Option<**f64**> | Speeds every effect up (2 = twice as fast) or down (0.5 = half speed). | [optional]
**color_scheme_toggle** | Option<**bool**> | Legacy: same as scheme.toggle.enabled. | [optional]
**scheme** | Option<[**models::PagesThemeRequestThemeMotionScheme**](pages_theme_request_theme_motion_scheme.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


