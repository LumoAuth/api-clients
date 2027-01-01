# LumoAuth.ApiClient.Model.NextStepCard

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Key** | **string** | Stable name of the card. Use it to tell cards apart between calls. | 
**Kind** | **string** |  | 
**Title** | **string** |  | 
**Body** | **string** |  | 
**Cause** | **string** | Why LumoAuth refused the request. | [optional] 
**Fix** | **string** | What to change. | [optional] 
**Facts** | [**List&lt;NextStepCardFactsInner&gt;**](NextStepCardFactsInner.md) |  | 
**Action** | [**NextStepCardAction**](NextStepCardAction.md) |  | [optional] 
**SecondaryAction** | [**NextStepCardSecondaryAction**](NextStepCardSecondaryAction.md) |  | [optional] 
**DocsUrl** | **string** |  | [optional] 
**Subject** | [**NextStepCardSubject**](NextStepCardSubject.md) |  | [optional] 
**At** | **DateTime?** |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

