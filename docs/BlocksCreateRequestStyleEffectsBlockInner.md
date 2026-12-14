# BlocksCreateRequestStyleEffectsBlockInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**kind** | **String** |  | 
**trigger** | Option<**String**> | Default depends on the kind (spin: hover, float: loop, blurIn: inView, spark: click). Pointer-follow kinds (tilt3d, magnet, spotlight) always follow the pointer. | [optional]
**duration** | Option<**i32**> | ms; default depends on the kind. | [optional]
**delay** | Option<**i32**> | ms | [optional]
**intensity** | Option<**f64**> | 1 is the default strength; for spin and flips it is the number of turns. | [optional]
**easing** | Option<**String**> |  | [optional]
**repeat** | Option<**i32**> |  | [optional]
**direction** | Option<**String**> | reverse spins counter-clockwise. | [optional]
**color** | Option<**String**> | For glow, shine, beams, rings, sparks and text effects; default the theme accent. | [optional]
**emoji** | Option<**String**> | emoji kind: what bursts out; default 🎉. | [optional]
**separator** | Option<**String**> | rotatingWords: splits the text into the words that take turns; default ·. | [optional]
**swap** | Option<**String**> | rotatingWords: how each word comes in; default fade. | [optional]
**order** | Option<**String**> | rotatingWords: take turns in order or at random; default sequence. | [optional]
**pause_on_hover** | Option<**bool**> | rotatingWords: hold the current word while the pointer is over it; default false. | [optional]
**locale** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


