# AskResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Allowed** | Pointer to **bool** |  | [optional] 
**Action** | Pointer to **string** |  | [optional] 
**Context** | Pointer to **map[string]interface{}** |  | [optional] 
**Reason** | Pointer to **string** |  | [optional] 
**DecidedBy** | Pointer to **string** | Which check produced the answer. Always pdp for a user caller. limit: a limit rule of the organization refused a use that the capability check allowed. | [optional] 
**Limit** | Pointer to **map[string]interface{}** | Only with decided_by limit: the rule (limit_id, rule, reason, action, scope, window, on_exceed, max_count, used_count, max_amount, used_amount, currency, window_ends_at). | [optional] 
**RetryAfter** | Pointer to **NullableInt32** | Only with decided_by limit: seconds until the window ends (also in the Retry-After header); null for a limit per task. | [optional] 
**NeedsApproval** | Pointer to **bool** | Only with decided_by limit: the rule sends a use above the ceiling to a person. Ask for an approval. | [optional] 
**AuditId** | Pointer to **string** |  | [optional] 
**ActionId** | Pointer to **string** | Agent callers: the id of the signed action record of this decision. Also sent as the Lumo-Action-Id response header. Send it back as action_id in the tool-call report. | [optional] 

## Methods

### NewAskResponse

`func NewAskResponse() *AskResponse`

NewAskResponse instantiates a new AskResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAskResponseWithDefaults

`func NewAskResponseWithDefaults() *AskResponse`

NewAskResponseWithDefaults instantiates a new AskResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetAllowed

`func (o *AskResponse) GetAllowed() bool`

GetAllowed returns the Allowed field if non-nil, zero value otherwise.

### GetAllowedOk

`func (o *AskResponse) GetAllowedOk() (*bool, bool)`

GetAllowedOk returns a tuple with the Allowed field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAllowed

`func (o *AskResponse) SetAllowed(v bool)`

SetAllowed sets Allowed field to given value.

### HasAllowed

`func (o *AskResponse) HasAllowed() bool`

HasAllowed returns a boolean if a field has been set.

### GetAction

`func (o *AskResponse) GetAction() string`

GetAction returns the Action field if non-nil, zero value otherwise.

### GetActionOk

`func (o *AskResponse) GetActionOk() (*string, bool)`

GetActionOk returns a tuple with the Action field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAction

`func (o *AskResponse) SetAction(v string)`

SetAction sets Action field to given value.

### HasAction

`func (o *AskResponse) HasAction() bool`

HasAction returns a boolean if a field has been set.

### GetContext

`func (o *AskResponse) GetContext() map[string]interface{}`

GetContext returns the Context field if non-nil, zero value otherwise.

### GetContextOk

`func (o *AskResponse) GetContextOk() (*map[string]interface{}, bool)`

GetContextOk returns a tuple with the Context field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetContext

`func (o *AskResponse) SetContext(v map[string]interface{})`

SetContext sets Context field to given value.

### HasContext

`func (o *AskResponse) HasContext() bool`

HasContext returns a boolean if a field has been set.

### GetReason

`func (o *AskResponse) GetReason() string`

GetReason returns the Reason field if non-nil, zero value otherwise.

### GetReasonOk

`func (o *AskResponse) GetReasonOk() (*string, bool)`

GetReasonOk returns a tuple with the Reason field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetReason

`func (o *AskResponse) SetReason(v string)`

SetReason sets Reason field to given value.

### HasReason

`func (o *AskResponse) HasReason() bool`

HasReason returns a boolean if a field has been set.

### GetDecidedBy

`func (o *AskResponse) GetDecidedBy() string`

GetDecidedBy returns the DecidedBy field if non-nil, zero value otherwise.

### GetDecidedByOk

`func (o *AskResponse) GetDecidedByOk() (*string, bool)`

GetDecidedByOk returns a tuple with the DecidedBy field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDecidedBy

`func (o *AskResponse) SetDecidedBy(v string)`

SetDecidedBy sets DecidedBy field to given value.

### HasDecidedBy

`func (o *AskResponse) HasDecidedBy() bool`

HasDecidedBy returns a boolean if a field has been set.

### GetLimit

`func (o *AskResponse) GetLimit() map[string]interface{}`

GetLimit returns the Limit field if non-nil, zero value otherwise.

### GetLimitOk

`func (o *AskResponse) GetLimitOk() (*map[string]interface{}, bool)`

GetLimitOk returns a tuple with the Limit field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetLimit

`func (o *AskResponse) SetLimit(v map[string]interface{})`

SetLimit sets Limit field to given value.

### HasLimit

`func (o *AskResponse) HasLimit() bool`

HasLimit returns a boolean if a field has been set.

### GetRetryAfter

`func (o *AskResponse) GetRetryAfter() int32`

GetRetryAfter returns the RetryAfter field if non-nil, zero value otherwise.

### GetRetryAfterOk

`func (o *AskResponse) GetRetryAfterOk() (*int32, bool)`

GetRetryAfterOk returns a tuple with the RetryAfter field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRetryAfter

`func (o *AskResponse) SetRetryAfter(v int32)`

SetRetryAfter sets RetryAfter field to given value.

### HasRetryAfter

`func (o *AskResponse) HasRetryAfter() bool`

HasRetryAfter returns a boolean if a field has been set.

### SetRetryAfterNil

`func (o *AskResponse) SetRetryAfterNil(b bool)`

 SetRetryAfterNil sets the value for RetryAfter to be an explicit nil

### UnsetRetryAfter
`func (o *AskResponse) UnsetRetryAfter()`

UnsetRetryAfter ensures that no value is present for RetryAfter, not even an explicit nil
### GetNeedsApproval

`func (o *AskResponse) GetNeedsApproval() bool`

GetNeedsApproval returns the NeedsApproval field if non-nil, zero value otherwise.

### GetNeedsApprovalOk

`func (o *AskResponse) GetNeedsApprovalOk() (*bool, bool)`

GetNeedsApprovalOk returns a tuple with the NeedsApproval field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetNeedsApproval

`func (o *AskResponse) SetNeedsApproval(v bool)`

SetNeedsApproval sets NeedsApproval field to given value.

### HasNeedsApproval

`func (o *AskResponse) HasNeedsApproval() bool`

HasNeedsApproval returns a boolean if a field has been set.

### GetAuditId

`func (o *AskResponse) GetAuditId() string`

GetAuditId returns the AuditId field if non-nil, zero value otherwise.

### GetAuditIdOk

`func (o *AskResponse) GetAuditIdOk() (*string, bool)`

GetAuditIdOk returns a tuple with the AuditId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAuditId

`func (o *AskResponse) SetAuditId(v string)`

SetAuditId sets AuditId field to given value.

### HasAuditId

`func (o *AskResponse) HasAuditId() bool`

HasAuditId returns a boolean if a field has been set.

### GetActionId

`func (o *AskResponse) GetActionId() string`

GetActionId returns the ActionId field if non-nil, zero value otherwise.

### GetActionIdOk

`func (o *AskResponse) GetActionIdOk() (*string, bool)`

GetActionIdOk returns a tuple with the ActionId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetActionId

`func (o *AskResponse) SetActionId(v string)`

SetActionId sets ActionId field to given value.

### HasActionId

`func (o *AskResponse) HasActionId() bool`

HasActionId returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


