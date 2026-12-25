# LumoAuth.ApiClient.Model.AdminTetherRulesReplaceRequestListItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Id** | **string** |  | [optional] 
**Name** | **string** |  | 
**Effect** | **string** | ask: the action waits until a person answers; without an answer in time it is blocked. | 
**Enabled** | **bool** |  | [optional] [default to true]
**Severity** | **string** | How serious a match is, for alerts. | [optional] [default to SeverityEnum.Medium]
**Mode** | **string** | Deny and Ask rules only. monitor: this rule records what it would have done. | [optional] [default to ModeEnum.Enforce]
**MonitorUntil** | **DateOnly?** | Deny and Ask rules with mode monitor: the day (UTC) from which the rule enforces by itself. | [optional] 
**Approver** | **Dictionary&lt;string, Object&gt;** | Ask rules only: who answers. &#x60;{\&quot;type\&quot;:\&quot;admins\&quot;}&#x60; (default), &#x60;{\&quot;type\&quot;:\&quot;user\&quot;,\&quot;user_id\&quot;:\&quot;&lt;id of a user of this organization&gt;\&quot;}&#x60; or &#x60;{\&quot;type\&quot;:\&quot;self\&quot;}&#x60; (the developer confirms in the coding tool). | [optional] 
**Match** | **Dictionary&lt;string, List&lt;string&gt;&gt;** | tools, capabilities, risks, commands, paths, mcp_servers, repos: lists of text. Every list that is sent must match. | 
**Message** | **string** |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

