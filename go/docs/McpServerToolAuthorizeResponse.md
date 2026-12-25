# McpServerToolAuthorizeResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Allowed** | Pointer to **bool** |  | [optional] 
**Reason** | Pointer to **string** |  | [optional] 
**MaxAge** | Pointer to **int32** | Single form, allowed answers: seconds for which the MCP server may reuse this answer. 0 when a limit rule counted the call: ask again for every call. | [optional] 
**Limit** | Pointer to **map[string]interface{}** | With reason limit_exceeded: the rule that refused the call (limit_id, rule, reason, action, scope, window, …). | [optional] 
**RetryAfter** | Pointer to **NullableInt32** | With reason limit_exceeded: seconds until the window of the rule ends. | [optional] 
**Message** | Pointer to **string** | With reason limit_exceeded: one sentence for the caller. | [optional] 
**NeedsApproval** | Pointer to **bool** | With reason limit_exceeded: the rule sends a call above the ceiling to a person. | [optional] 
**Tier** | Pointer to **string** | The kind of the tool: one of the six kinds of the LumoAuth Guard. | [optional] 
**Effect** | Pointer to **string** |  | [optional] 
**Subject** | Pointer to **map[string]interface{}** |  | [optional] 
**Resource** | Pointer to **map[string]interface{}** |  | [optional] 
**Decisions** | Pointer to **map[string]interface{}** | List form only: tool name to {allowed, reason, tier, effect}. | [optional] 

## Methods

### NewMcpServerToolAuthorizeResponse

`func NewMcpServerToolAuthorizeResponse() *McpServerToolAuthorizeResponse`

NewMcpServerToolAuthorizeResponse instantiates a new McpServerToolAuthorizeResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewMcpServerToolAuthorizeResponseWithDefaults

`func NewMcpServerToolAuthorizeResponseWithDefaults() *McpServerToolAuthorizeResponse`

NewMcpServerToolAuthorizeResponseWithDefaults instantiates a new McpServerToolAuthorizeResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetAllowed

`func (o *McpServerToolAuthorizeResponse) GetAllowed() bool`

GetAllowed returns the Allowed field if non-nil, zero value otherwise.

### GetAllowedOk

`func (o *McpServerToolAuthorizeResponse) GetAllowedOk() (*bool, bool)`

GetAllowedOk returns a tuple with the Allowed field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAllowed

`func (o *McpServerToolAuthorizeResponse) SetAllowed(v bool)`

SetAllowed sets Allowed field to given value.

### HasAllowed

`func (o *McpServerToolAuthorizeResponse) HasAllowed() bool`

HasAllowed returns a boolean if a field has been set.

### GetReason

`func (o *McpServerToolAuthorizeResponse) GetReason() string`

GetReason returns the Reason field if non-nil, zero value otherwise.

### GetReasonOk

`func (o *McpServerToolAuthorizeResponse) GetReasonOk() (*string, bool)`

GetReasonOk returns a tuple with the Reason field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetReason

`func (o *McpServerToolAuthorizeResponse) SetReason(v string)`

SetReason sets Reason field to given value.

### HasReason

`func (o *McpServerToolAuthorizeResponse) HasReason() bool`

HasReason returns a boolean if a field has been set.

### GetMaxAge

`func (o *McpServerToolAuthorizeResponse) GetMaxAge() int32`

GetMaxAge returns the MaxAge field if non-nil, zero value otherwise.

### GetMaxAgeOk

`func (o *McpServerToolAuthorizeResponse) GetMaxAgeOk() (*int32, bool)`

GetMaxAgeOk returns a tuple with the MaxAge field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMaxAge

`func (o *McpServerToolAuthorizeResponse) SetMaxAge(v int32)`

SetMaxAge sets MaxAge field to given value.

### HasMaxAge

`func (o *McpServerToolAuthorizeResponse) HasMaxAge() bool`

HasMaxAge returns a boolean if a field has been set.

### GetLimit

`func (o *McpServerToolAuthorizeResponse) GetLimit() map[string]interface{}`

GetLimit returns the Limit field if non-nil, zero value otherwise.

### GetLimitOk

`func (o *McpServerToolAuthorizeResponse) GetLimitOk() (*map[string]interface{}, bool)`

GetLimitOk returns a tuple with the Limit field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetLimit

`func (o *McpServerToolAuthorizeResponse) SetLimit(v map[string]interface{})`

SetLimit sets Limit field to given value.

### HasLimit

`func (o *McpServerToolAuthorizeResponse) HasLimit() bool`

HasLimit returns a boolean if a field has been set.

### GetRetryAfter

`func (o *McpServerToolAuthorizeResponse) GetRetryAfter() int32`

GetRetryAfter returns the RetryAfter field if non-nil, zero value otherwise.

### GetRetryAfterOk

`func (o *McpServerToolAuthorizeResponse) GetRetryAfterOk() (*int32, bool)`

GetRetryAfterOk returns a tuple with the RetryAfter field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRetryAfter

`func (o *McpServerToolAuthorizeResponse) SetRetryAfter(v int32)`

SetRetryAfter sets RetryAfter field to given value.

### HasRetryAfter

`func (o *McpServerToolAuthorizeResponse) HasRetryAfter() bool`

HasRetryAfter returns a boolean if a field has been set.

### SetRetryAfterNil

`func (o *McpServerToolAuthorizeResponse) SetRetryAfterNil(b bool)`

 SetRetryAfterNil sets the value for RetryAfter to be an explicit nil

### UnsetRetryAfter
`func (o *McpServerToolAuthorizeResponse) UnsetRetryAfter()`

UnsetRetryAfter ensures that no value is present for RetryAfter, not even an explicit nil
### GetMessage

`func (o *McpServerToolAuthorizeResponse) GetMessage() string`

GetMessage returns the Message field if non-nil, zero value otherwise.

### GetMessageOk

`func (o *McpServerToolAuthorizeResponse) GetMessageOk() (*string, bool)`

GetMessageOk returns a tuple with the Message field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMessage

`func (o *McpServerToolAuthorizeResponse) SetMessage(v string)`

SetMessage sets Message field to given value.

### HasMessage

`func (o *McpServerToolAuthorizeResponse) HasMessage() bool`

HasMessage returns a boolean if a field has been set.

### GetNeedsApproval

`func (o *McpServerToolAuthorizeResponse) GetNeedsApproval() bool`

GetNeedsApproval returns the NeedsApproval field if non-nil, zero value otherwise.

### GetNeedsApprovalOk

`func (o *McpServerToolAuthorizeResponse) GetNeedsApprovalOk() (*bool, bool)`

GetNeedsApprovalOk returns a tuple with the NeedsApproval field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetNeedsApproval

`func (o *McpServerToolAuthorizeResponse) SetNeedsApproval(v bool)`

SetNeedsApproval sets NeedsApproval field to given value.

### HasNeedsApproval

`func (o *McpServerToolAuthorizeResponse) HasNeedsApproval() bool`

HasNeedsApproval returns a boolean if a field has been set.

### GetTier

`func (o *McpServerToolAuthorizeResponse) GetTier() string`

GetTier returns the Tier field if non-nil, zero value otherwise.

### GetTierOk

`func (o *McpServerToolAuthorizeResponse) GetTierOk() (*string, bool)`

GetTierOk returns a tuple with the Tier field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTier

`func (o *McpServerToolAuthorizeResponse) SetTier(v string)`

SetTier sets Tier field to given value.

### HasTier

`func (o *McpServerToolAuthorizeResponse) HasTier() bool`

HasTier returns a boolean if a field has been set.

### GetEffect

`func (o *McpServerToolAuthorizeResponse) GetEffect() string`

GetEffect returns the Effect field if non-nil, zero value otherwise.

### GetEffectOk

`func (o *McpServerToolAuthorizeResponse) GetEffectOk() (*string, bool)`

GetEffectOk returns a tuple with the Effect field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEffect

`func (o *McpServerToolAuthorizeResponse) SetEffect(v string)`

SetEffect sets Effect field to given value.

### HasEffect

`func (o *McpServerToolAuthorizeResponse) HasEffect() bool`

HasEffect returns a boolean if a field has been set.

### GetSubject

`func (o *McpServerToolAuthorizeResponse) GetSubject() map[string]interface{}`

GetSubject returns the Subject field if non-nil, zero value otherwise.

### GetSubjectOk

`func (o *McpServerToolAuthorizeResponse) GetSubjectOk() (*map[string]interface{}, bool)`

GetSubjectOk returns a tuple with the Subject field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSubject

`func (o *McpServerToolAuthorizeResponse) SetSubject(v map[string]interface{})`

SetSubject sets Subject field to given value.

### HasSubject

`func (o *McpServerToolAuthorizeResponse) HasSubject() bool`

HasSubject returns a boolean if a field has been set.

### GetResource

`func (o *McpServerToolAuthorizeResponse) GetResource() map[string]interface{}`

GetResource returns the Resource field if non-nil, zero value otherwise.

### GetResourceOk

`func (o *McpServerToolAuthorizeResponse) GetResourceOk() (*map[string]interface{}, bool)`

GetResourceOk returns a tuple with the Resource field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetResource

`func (o *McpServerToolAuthorizeResponse) SetResource(v map[string]interface{})`

SetResource sets Resource field to given value.

### HasResource

`func (o *McpServerToolAuthorizeResponse) HasResource() bool`

HasResource returns a boolean if a field has been set.

### GetDecisions

`func (o *McpServerToolAuthorizeResponse) GetDecisions() map[string]interface{}`

GetDecisions returns the Decisions field if non-nil, zero value otherwise.

### GetDecisionsOk

`func (o *McpServerToolAuthorizeResponse) GetDecisionsOk() (*map[string]interface{}, bool)`

GetDecisionsOk returns a tuple with the Decisions field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDecisions

`func (o *McpServerToolAuthorizeResponse) SetDecisions(v map[string]interface{})`

SetDecisions sets Decisions field to given value.

### HasDecisions

`func (o *McpServerToolAuthorizeResponse) HasDecisions() bool`

HasDecisions returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


