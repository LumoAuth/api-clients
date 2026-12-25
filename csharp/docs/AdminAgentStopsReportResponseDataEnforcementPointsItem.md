# LumoAuth.ApiClient.Model.AdminAgentStopsReportResponseDataEnforcementPointsItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Type** | **string** |  | [optional] 
**Name** | **string** |  | [optional] 
**State** | **string** | enforced: LumoAuth itself. confirmed: the point asked LumoAuth after the stop. until_token_expiry: it held a live token and has not asked since. not_asked_since: no live token and no question since the stop. | [optional] 
**LastCheckedAt** | **DateTime?** |  | [optional] 
**TokenExpiresAt** | **DateTime?** |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

