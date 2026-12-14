# BlocksCreateRequestStyleSurface

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**preset** | Option<**String**> | Named starting point; the other keys override it. | [optional]
**fill** | Option<**String**> | none | solid (color) | gradient | image | glass | tint (accent/secondary wash). | [optional]
**color** | Option<**String**> | Solid fill colour. | [optional]
**gradient** | Option<[**models::BlocksCreateRequestStyleSurfaceGradient**](blocks_create_request_style_surface_gradient.md)> |  | [optional]
**image** | Option<[**models::BlocksCreateRequestStyleSurfaceImage**](blocks_create_request_style_surface_image.md)> |  | [optional]
**glass** | Option<[**models::BlocksCreateRequestStyleSurfaceGlass**](blocks_create_request_style_surface_glass.md)> |  | [optional]
**tint** | Option<[**models::BlocksCreateRequestStyleSurfaceTint**](blocks_create_request_style_surface_tint.md)> |  | [optional]
**border** | Option<[**models::BlocksCreateRequestStyleSurfaceBorder**](blocks_create_request_style_surface_border.md)> |  | [optional]
**shadow** | Option<[**models::BlocksCreateRequestStyleSurfaceShadow**](blocks_create_request_style_surface_shadow.md)> |  | [optional]
**padding** | Option<**String**> | Density. | [optional]
**radius** | Option<**i32**> | Corner radius in px (sets the card shape token). | [optional]
**text** | Option<**String**> | Use a colour like #4f46e5, #4f46e580 (with transparency), rgb(79 70 229 / 50%), hsl(243 75% 59%), oklch(0.51 0.23 277) or a name like white. | [optional]
**hover** | Option<**String**> |  | [optional]
**hover_ms** | Option<**i32**> | Hover transition in ms (off under reduced motion). | [optional]
**accent** | Option<**String**> | Accent for this surface: icon tile, accent borders, glow. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


