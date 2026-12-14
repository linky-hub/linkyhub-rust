# DraftsSaveRequestBlocksInnerStyle

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**text_color** | Option<**String**> | Use a colour like #4f46e5, #4f46e580 (with transparency), rgb(79 70 229 / 50%), hsl(243 75% 59%), oklch(0.51 0.23 277) or a name like white. | [optional]
**background_color** | Option<**String**> | Fills the block wrapper. | [optional]
**button_color** | Option<**String**> | Overrides the theme button colour inside this block. | [optional]
**accent_color** | Option<**String**> | Use a colour like #4f46e5, #4f46e580 (with transparency), rgb(79 70 229 / 50%), hsl(243 75% 59%), oklch(0.51 0.23 277) or a name like white. | [optional]
**border_color** | Option<**String**> | Use a colour like #4f46e5, #4f46e580 (with transparency), rgb(79 70 229 / 50%), hsl(243 75% 59%), oklch(0.51 0.23 277) or a name like white. | [optional]
**radius** | Option<**i32**> | Corner radius in px for this block: its wrapper, buttons and every surface in it (cards, tiles, chips, inputs, media). Overrides the theme corners. | [optional]
**padding** | Option<**i32**> | Inner padding in px. | [optional]
**space_above** | Option<**i32**> | Space above this block in px (-32 to 160); replaces the theme gap between blocks there. Unset = the theme gap. | [optional]
**space_below** | Option<**i32**> | Space below this block in px (-32 to 160); replaces the theme gap between blocks there. Unset = the theme gap. | [optional]
**font_family** | Option<[**models::BlocksCreateRequestStyleFontFamily**](blocks_create_request_style_fontFamily.md)> |  | [optional]
**align** | Option<**String**> | Content alignment; overrides the theme default (components.spacing.align). | [optional]
**look** | Option<[**models::BlocksCreateRequestStyleLook**](blocks_create_request_style_look.md)> |  | [optional]
**media_load** | Option<[**models::BlocksCreateRequestStyleMediaLoad**](blocks_create_request_style_mediaLoad.md)> |  | [optional]
**surface** | Option<[**models::BlocksUpdateRequestStyleSurface**](blocks_update_request_style_surface.md)> |  | [optional]
**animation** | Option<**String**> |  | [optional]
**animation_options** | Option<[**models::BlocksCreateRequestStyleAnimationOptions**](blocks_create_request_style_animationOptions.md)> |  | [optional]
**reveal** | Option<**String**> | How this block enters with the page's reveal on scroll (theme motion.reveal); none opts it out. Absent = the page's style. | [optional]
**item_stagger** | Option<**i32**> | Items of this block (cards, stats, images…) enter one after another, this many ms apart (0 to 400), when the block appears. Off for reduced motion. Absent/0 = together. | [optional]
**effects** | Option<[**models::BlocksCreateRequestStyleEffects**](blocks_create_request_style_effects.md)> |  | [optional]
**item_effects** | Option<[**Vec<models::BlocksCreateRequestStyleItemEffectsInner>**](blocks_create_request_style_itemEffects_inner.md)> | Effects on one item only (the Nth link, card, image…): [{ item: 2, effects: [{ kind: \"glow\" }] }]. Wins over the item effects above. | [optional]
**device** | Option<**String**> | Show the block only on this device (CSS, breakpoint 768px). Absent = both. | [optional]
**responsive** | Option<[**models::BlocksCreateRequestStyleResponsive**](blocks_create_request_style_responsive.md)> |  | [optional]
**responsive_style** | Option<[**models::BlocksCreateRequestStyleResponsiveStyle**](blocks_create_request_style_responsiveStyle.md)> |  | [optional]
**order** | Option<[**models::BlocksCreateRequestStyleOrder**](blocks_create_request_style_order.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


