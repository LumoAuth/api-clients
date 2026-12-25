

# CreateApprovalResponse


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**approvalToken** | **String** |  |  [optional] |
|**status** | **String** |  |  [optional] |
|**expiresAt** | **OffsetDateTime** |  |  [optional] |
|**taskId** | **String** |  |  [optional] |
|**impact** | **String** |  |  [optional] |
|**delivery** | [**List&lt;DeliveryEnum&gt;**](#List&lt;DeliveryEnum&gt;) | Where the request went: &#x60;push&#x60; (the LumoAuth app), &#x60;slack&#x60;, &#x60;discord&#x60;, &#x60;inbox&#x60; (the owner&#39;s approvals inbox in the portal; only for a request without on_behalf_of). |  [optional] |
|**approvalUrl** | **URI** | Only for a request without on_behalf_of: the page where the owner answers after signing in. The address carries no credential; show it to the person who runs the agent. |  [optional] |



## Enum: List&lt;DeliveryEnum&gt;

| Name | Value |
|---- | -----|
| PUSH | &quot;push&quot; |
| SLACK | &quot;slack&quot; |
| DISCORD | &quot;discord&quot; |
| INBOX | &quot;inbox&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



