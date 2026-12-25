# AdminMcpServersToolsListResponseDataItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Name** | Pointer to **string** |  | [optional] 
**State** | Pointer to **string** |  | [optional] 
**Kind** | Pointer to **string** | One of the six kinds of the LumoAuth Guard. It decides which rule of the per-tool grants applies. It is the administrator&#39;s choice, else the kind that was stored when the definition was approved, else (never approved) the kind that the name says. | [optional] 
**SuggestedKind** | Pointer to **string** | The kind that the name and the definition of the tool suggest now. It differs from &#x60;kind&#x60; when an administrator chose another kind, and for a tool that was approved under earlier name rules. | [optional] 
**Grantable** | Pointer to **bool** | False for a tool whose name is longer than 80 bytes of UTF-8, holds \&quot;/\&quot;, \&quot;:\&quot;, \&quot;#\&quot; or \&quot;*\&quot;, or holds a control character. Such a tool can never be granted, checked or approved. Rename it in the MCP server. | [optional] 
**NotGrantableReason** | Pointer to **NullableString** |  | [optional] 
**NotGrantableMessage** | Pointer to **NullableString** |  | [optional] 
**Effect** | Pointer to **string** | What a call of the tool meets right now, from the function that decides a call. &#x60;not_grantable&#x60;: the name can never be granted. &#x60;withheld&#x60;: tool pinning withholds the tool until its definition is approved. &#x60;block&#x60;, &#x60;everyone&#x60;, &#x60;ask&#x60;, &#x60;grant&#x60;: the rule for the tool&#39;s kind; a tool without an approved definition needs a grant unless its kind is blocked. Read it together with &#x60;tool_policy_enabled&#x60;: while per-tool grants are off, the server does not ask about a tool that is neither &#x60;not_grantable&#x60; nor &#x60;withheld&#x60;. | [optional] 
**RuleEffect** | Pointer to **string** | The rule for the tool&#39;s kind alone, without the name rule and tool pinning. | [optional] 
**ApprovedHash** | Pointer to **NullableString** |  | [optional] 
**WaitingHash** | Pointer to **NullableString** |  | [optional] 
**Present** | Pointer to **bool** | Whether the last complete report listed the tool. | [optional] 
**FirstSeenAt** | Pointer to **time.Time** |  | [optional] 
**LastSeenAt** | Pointer to **time.Time** |  | [optional] 

## Methods

### NewAdminMcpServersToolsListResponseDataItem

`func NewAdminMcpServersToolsListResponseDataItem() *AdminMcpServersToolsListResponseDataItem`

NewAdminMcpServersToolsListResponseDataItem instantiates a new AdminMcpServersToolsListResponseDataItem object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminMcpServersToolsListResponseDataItemWithDefaults

`func NewAdminMcpServersToolsListResponseDataItemWithDefaults() *AdminMcpServersToolsListResponseDataItem`

NewAdminMcpServersToolsListResponseDataItemWithDefaults instantiates a new AdminMcpServersToolsListResponseDataItem object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetName

`func (o *AdminMcpServersToolsListResponseDataItem) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *AdminMcpServersToolsListResponseDataItem) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *AdminMcpServersToolsListResponseDataItem) SetName(v string)`

SetName sets Name field to given value.

### HasName

`func (o *AdminMcpServersToolsListResponseDataItem) HasName() bool`

HasName returns a boolean if a field has been set.

### GetState

`func (o *AdminMcpServersToolsListResponseDataItem) GetState() string`

GetState returns the State field if non-nil, zero value otherwise.

### GetStateOk

`func (o *AdminMcpServersToolsListResponseDataItem) GetStateOk() (*string, bool)`

GetStateOk returns a tuple with the State field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetState

`func (o *AdminMcpServersToolsListResponseDataItem) SetState(v string)`

SetState sets State field to given value.

### HasState

`func (o *AdminMcpServersToolsListResponseDataItem) HasState() bool`

HasState returns a boolean if a field has been set.

### GetKind

`func (o *AdminMcpServersToolsListResponseDataItem) GetKind() string`

GetKind returns the Kind field if non-nil, zero value otherwise.

### GetKindOk

`func (o *AdminMcpServersToolsListResponseDataItem) GetKindOk() (*string, bool)`

GetKindOk returns a tuple with the Kind field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetKind

`func (o *AdminMcpServersToolsListResponseDataItem) SetKind(v string)`

SetKind sets Kind field to given value.

### HasKind

`func (o *AdminMcpServersToolsListResponseDataItem) HasKind() bool`

HasKind returns a boolean if a field has been set.

### GetSuggestedKind

`func (o *AdminMcpServersToolsListResponseDataItem) GetSuggestedKind() string`

GetSuggestedKind returns the SuggestedKind field if non-nil, zero value otherwise.

### GetSuggestedKindOk

`func (o *AdminMcpServersToolsListResponseDataItem) GetSuggestedKindOk() (*string, bool)`

GetSuggestedKindOk returns a tuple with the SuggestedKind field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSuggestedKind

`func (o *AdminMcpServersToolsListResponseDataItem) SetSuggestedKind(v string)`

SetSuggestedKind sets SuggestedKind field to given value.

### HasSuggestedKind

`func (o *AdminMcpServersToolsListResponseDataItem) HasSuggestedKind() bool`

HasSuggestedKind returns a boolean if a field has been set.

### GetGrantable

`func (o *AdminMcpServersToolsListResponseDataItem) GetGrantable() bool`

GetGrantable returns the Grantable field if non-nil, zero value otherwise.

### GetGrantableOk

`func (o *AdminMcpServersToolsListResponseDataItem) GetGrantableOk() (*bool, bool)`

GetGrantableOk returns a tuple with the Grantable field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetGrantable

`func (o *AdminMcpServersToolsListResponseDataItem) SetGrantable(v bool)`

SetGrantable sets Grantable field to given value.

### HasGrantable

`func (o *AdminMcpServersToolsListResponseDataItem) HasGrantable() bool`

HasGrantable returns a boolean if a field has been set.

### GetNotGrantableReason

`func (o *AdminMcpServersToolsListResponseDataItem) GetNotGrantableReason() string`

GetNotGrantableReason returns the NotGrantableReason field if non-nil, zero value otherwise.

### GetNotGrantableReasonOk

`func (o *AdminMcpServersToolsListResponseDataItem) GetNotGrantableReasonOk() (*string, bool)`

GetNotGrantableReasonOk returns a tuple with the NotGrantableReason field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetNotGrantableReason

`func (o *AdminMcpServersToolsListResponseDataItem) SetNotGrantableReason(v string)`

SetNotGrantableReason sets NotGrantableReason field to given value.

### HasNotGrantableReason

`func (o *AdminMcpServersToolsListResponseDataItem) HasNotGrantableReason() bool`

HasNotGrantableReason returns a boolean if a field has been set.

### SetNotGrantableReasonNil

`func (o *AdminMcpServersToolsListResponseDataItem) SetNotGrantableReasonNil(b bool)`

 SetNotGrantableReasonNil sets the value for NotGrantableReason to be an explicit nil

### UnsetNotGrantableReason
`func (o *AdminMcpServersToolsListResponseDataItem) UnsetNotGrantableReason()`

UnsetNotGrantableReason ensures that no value is present for NotGrantableReason, not even an explicit nil
### GetNotGrantableMessage

`func (o *AdminMcpServersToolsListResponseDataItem) GetNotGrantableMessage() string`

GetNotGrantableMessage returns the NotGrantableMessage field if non-nil, zero value otherwise.

### GetNotGrantableMessageOk

`func (o *AdminMcpServersToolsListResponseDataItem) GetNotGrantableMessageOk() (*string, bool)`

GetNotGrantableMessageOk returns a tuple with the NotGrantableMessage field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetNotGrantableMessage

`func (o *AdminMcpServersToolsListResponseDataItem) SetNotGrantableMessage(v string)`

SetNotGrantableMessage sets NotGrantableMessage field to given value.

### HasNotGrantableMessage

`func (o *AdminMcpServersToolsListResponseDataItem) HasNotGrantableMessage() bool`

HasNotGrantableMessage returns a boolean if a field has been set.

### SetNotGrantableMessageNil

`func (o *AdminMcpServersToolsListResponseDataItem) SetNotGrantableMessageNil(b bool)`

 SetNotGrantableMessageNil sets the value for NotGrantableMessage to be an explicit nil

### UnsetNotGrantableMessage
`func (o *AdminMcpServersToolsListResponseDataItem) UnsetNotGrantableMessage()`

UnsetNotGrantableMessage ensures that no value is present for NotGrantableMessage, not even an explicit nil
### GetEffect

`func (o *AdminMcpServersToolsListResponseDataItem) GetEffect() string`

GetEffect returns the Effect field if non-nil, zero value otherwise.

### GetEffectOk

`func (o *AdminMcpServersToolsListResponseDataItem) GetEffectOk() (*string, bool)`

GetEffectOk returns a tuple with the Effect field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEffect

`func (o *AdminMcpServersToolsListResponseDataItem) SetEffect(v string)`

SetEffect sets Effect field to given value.

### HasEffect

`func (o *AdminMcpServersToolsListResponseDataItem) HasEffect() bool`

HasEffect returns a boolean if a field has been set.

### GetRuleEffect

`func (o *AdminMcpServersToolsListResponseDataItem) GetRuleEffect() string`

GetRuleEffect returns the RuleEffect field if non-nil, zero value otherwise.

### GetRuleEffectOk

`func (o *AdminMcpServersToolsListResponseDataItem) GetRuleEffectOk() (*string, bool)`

GetRuleEffectOk returns a tuple with the RuleEffect field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRuleEffect

`func (o *AdminMcpServersToolsListResponseDataItem) SetRuleEffect(v string)`

SetRuleEffect sets RuleEffect field to given value.

### HasRuleEffect

`func (o *AdminMcpServersToolsListResponseDataItem) HasRuleEffect() bool`

HasRuleEffect returns a boolean if a field has been set.

### GetApprovedHash

`func (o *AdminMcpServersToolsListResponseDataItem) GetApprovedHash() string`

GetApprovedHash returns the ApprovedHash field if non-nil, zero value otherwise.

### GetApprovedHashOk

`func (o *AdminMcpServersToolsListResponseDataItem) GetApprovedHashOk() (*string, bool)`

GetApprovedHashOk returns a tuple with the ApprovedHash field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetApprovedHash

`func (o *AdminMcpServersToolsListResponseDataItem) SetApprovedHash(v string)`

SetApprovedHash sets ApprovedHash field to given value.

### HasApprovedHash

`func (o *AdminMcpServersToolsListResponseDataItem) HasApprovedHash() bool`

HasApprovedHash returns a boolean if a field has been set.

### SetApprovedHashNil

`func (o *AdminMcpServersToolsListResponseDataItem) SetApprovedHashNil(b bool)`

 SetApprovedHashNil sets the value for ApprovedHash to be an explicit nil

### UnsetApprovedHash
`func (o *AdminMcpServersToolsListResponseDataItem) UnsetApprovedHash()`

UnsetApprovedHash ensures that no value is present for ApprovedHash, not even an explicit nil
### GetWaitingHash

`func (o *AdminMcpServersToolsListResponseDataItem) GetWaitingHash() string`

GetWaitingHash returns the WaitingHash field if non-nil, zero value otherwise.

### GetWaitingHashOk

`func (o *AdminMcpServersToolsListResponseDataItem) GetWaitingHashOk() (*string, bool)`

GetWaitingHashOk returns a tuple with the WaitingHash field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetWaitingHash

`func (o *AdminMcpServersToolsListResponseDataItem) SetWaitingHash(v string)`

SetWaitingHash sets WaitingHash field to given value.

### HasWaitingHash

`func (o *AdminMcpServersToolsListResponseDataItem) HasWaitingHash() bool`

HasWaitingHash returns a boolean if a field has been set.

### SetWaitingHashNil

`func (o *AdminMcpServersToolsListResponseDataItem) SetWaitingHashNil(b bool)`

 SetWaitingHashNil sets the value for WaitingHash to be an explicit nil

### UnsetWaitingHash
`func (o *AdminMcpServersToolsListResponseDataItem) UnsetWaitingHash()`

UnsetWaitingHash ensures that no value is present for WaitingHash, not even an explicit nil
### GetPresent

`func (o *AdminMcpServersToolsListResponseDataItem) GetPresent() bool`

GetPresent returns the Present field if non-nil, zero value otherwise.

### GetPresentOk

`func (o *AdminMcpServersToolsListResponseDataItem) GetPresentOk() (*bool, bool)`

GetPresentOk returns a tuple with the Present field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPresent

`func (o *AdminMcpServersToolsListResponseDataItem) SetPresent(v bool)`

SetPresent sets Present field to given value.

### HasPresent

`func (o *AdminMcpServersToolsListResponseDataItem) HasPresent() bool`

HasPresent returns a boolean if a field has been set.

### GetFirstSeenAt

`func (o *AdminMcpServersToolsListResponseDataItem) GetFirstSeenAt() time.Time`

GetFirstSeenAt returns the FirstSeenAt field if non-nil, zero value otherwise.

### GetFirstSeenAtOk

`func (o *AdminMcpServersToolsListResponseDataItem) GetFirstSeenAtOk() (*time.Time, bool)`

GetFirstSeenAtOk returns a tuple with the FirstSeenAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFirstSeenAt

`func (o *AdminMcpServersToolsListResponseDataItem) SetFirstSeenAt(v time.Time)`

SetFirstSeenAt sets FirstSeenAt field to given value.

### HasFirstSeenAt

`func (o *AdminMcpServersToolsListResponseDataItem) HasFirstSeenAt() bool`

HasFirstSeenAt returns a boolean if a field has been set.

### GetLastSeenAt

`func (o *AdminMcpServersToolsListResponseDataItem) GetLastSeenAt() time.Time`

GetLastSeenAt returns the LastSeenAt field if non-nil, zero value otherwise.

### GetLastSeenAtOk

`func (o *AdminMcpServersToolsListResponseDataItem) GetLastSeenAtOk() (*time.Time, bool)`

GetLastSeenAtOk returns a tuple with the LastSeenAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetLastSeenAt

`func (o *AdminMcpServersToolsListResponseDataItem) SetLastSeenAt(v time.Time)`

SetLastSeenAt sets LastSeenAt field to given value.

### HasLastSeenAt

`func (o *AdminMcpServersToolsListResponseDataItem) HasLastSeenAt() bool`

HasLastSeenAt returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


