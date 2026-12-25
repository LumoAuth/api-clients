# LumoAuth.ApiClient.Model.AskResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Allowed** | **bool** |  | [optional] 
**Action** | **string** |  | [optional] 
**Context** | **Object** |  | [optional] 
**Reason** | **string** |  | [optional] 
**DecidedBy** | **string** | Which check produced the answer. Always pdp for a user caller. limit: a limit rule of the organization refused a use that the capability check allowed. | [optional] 
**Limit** | **Object** | Only with decided_by limit: the rule (limit_id, rule, reason, action, scope, window, on_exceed, max_count, used_count, max_amount, used_amount, currency, window_ends_at). | [optional] 
**RetryAfter** | **int?** | Only with decided_by limit: seconds until the window ends (also in the Retry-After header); null for a limit per task. | [optional] 
**NeedsApproval** | **bool** | Only with decided_by limit: the rule sends a use above the ceiling to a person. Ask for an approval. | [optional] 
**AuditId** | **string** |  | [optional] 
**ActionId** | **string** | Agent callers: the id of the signed action record of this decision. Also sent as the Lumo-Action-Id response header. Send it back as action_id in the tool-call report. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

