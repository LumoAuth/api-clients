# LumoAuth.ApiClient.Model.CheckPermissionsBulkRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Permissions** | **List&lt;string&gt;** |  | 
**Context** | **Dictionary&lt;string, Object&gt;** | Optional: resource_id and the slugs of defined environment attributes. | [optional] 
**Subject** | **Dictionary&lt;string, Object&gt;** | Optional: the user or agent to ask about ({\&quot;type\&quot;: \&quot;user\&quot;|\&quot;agent\&quot;, \&quot;id\&quot;: \&quot;&lt;id&gt;\&quot;}). Without it the check is about the caller. Another subject needs the authz:check scope on the access token or API key. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

