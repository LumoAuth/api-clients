# AdminAgentLimitsUpdateRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Action** | Pointer to **string** | The action that the rule limits, in the form &lt;resource&gt;:&lt;action&gt;, for example refunds:create. refunds:* covers every action of the resource. * covers every action and takes max_count only. The dot form (refunds.create) is refused. A tool of an MCP server is mcp:&lt;server id&gt;:&lt;tool&gt;, with the tool name as the server spells it (at most 80 bytes; no \&quot;/\&quot;, \&quot;:\&quot;, \&quot;#\&quot;, \&quot;*\&quot; or control character); mcp:&lt;server id&gt;:* covers every tool of the server. | [optional] 
**AgentId** | Pointer to **NullableString** | The agent that the rule is for. Leave it out, or send null, for a rule that applies to every agent of the organization. | [optional] 
**Scope** | Pointer to **string** | What gets its own counter: agent (default), user (the user whom the agent acts for), task (one just-in-time task) or organization (every agent together). | [optional] 
**Window** | Pointer to **string** | The time over which the rule counts: minute, hour, day or month (aligned to the clock in UTC), or task (the whole life of one just-in-time task). | [optional] 
**MaxCount** | Pointer to **NullableInt32** | The most uses in one window: a whole number from 1 to 1,000,000. | [optional] 
**MaxAmount** | Pointer to **NullableString** | The most that the amounts of the uses may sum up to in one window, as a decimal string such as \&quot;500.00\&quot;. Needs currency. A call for an action with such a rule must state its amount. | [optional] 
**Currency** | Pointer to **NullableString** | The ISO 4217 code of max_amount in upper case, for example USD. Amounts in another currency are not counted by this rule; they need a rule of their own. | [optional] 
**OnExceed** | Pointer to **string** | deny (default): a use over the ceiling is refused. review: it is sent to a person, and counted when that person approves it. | [optional] 
**Enabled** | Pointer to **bool** | false switches the rule off without deleting it. Default true. | [optional] 

## Methods

### NewAdminAgentLimitsUpdateRequest

`func NewAdminAgentLimitsUpdateRequest() *AdminAgentLimitsUpdateRequest`

NewAdminAgentLimitsUpdateRequest instantiates a new AdminAgentLimitsUpdateRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminAgentLimitsUpdateRequestWithDefaults

`func NewAdminAgentLimitsUpdateRequestWithDefaults() *AdminAgentLimitsUpdateRequest`

NewAdminAgentLimitsUpdateRequestWithDefaults instantiates a new AdminAgentLimitsUpdateRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetAction

`func (o *AdminAgentLimitsUpdateRequest) GetAction() string`

GetAction returns the Action field if non-nil, zero value otherwise.

### GetActionOk

`func (o *AdminAgentLimitsUpdateRequest) GetActionOk() (*string, bool)`

GetActionOk returns a tuple with the Action field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAction

`func (o *AdminAgentLimitsUpdateRequest) SetAction(v string)`

SetAction sets Action field to given value.

### HasAction

`func (o *AdminAgentLimitsUpdateRequest) HasAction() bool`

HasAction returns a boolean if a field has been set.

### GetAgentId

`func (o *AdminAgentLimitsUpdateRequest) GetAgentId() string`

GetAgentId returns the AgentId field if non-nil, zero value otherwise.

### GetAgentIdOk

`func (o *AdminAgentLimitsUpdateRequest) GetAgentIdOk() (*string, bool)`

GetAgentIdOk returns a tuple with the AgentId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAgentId

`func (o *AdminAgentLimitsUpdateRequest) SetAgentId(v string)`

SetAgentId sets AgentId field to given value.

### HasAgentId

`func (o *AdminAgentLimitsUpdateRequest) HasAgentId() bool`

HasAgentId returns a boolean if a field has been set.

### SetAgentIdNil

`func (o *AdminAgentLimitsUpdateRequest) SetAgentIdNil(b bool)`

 SetAgentIdNil sets the value for AgentId to be an explicit nil

### UnsetAgentId
`func (o *AdminAgentLimitsUpdateRequest) UnsetAgentId()`

UnsetAgentId ensures that no value is present for AgentId, not even an explicit nil
### GetScope

`func (o *AdminAgentLimitsUpdateRequest) GetScope() string`

GetScope returns the Scope field if non-nil, zero value otherwise.

### GetScopeOk

`func (o *AdminAgentLimitsUpdateRequest) GetScopeOk() (*string, bool)`

GetScopeOk returns a tuple with the Scope field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetScope

`func (o *AdminAgentLimitsUpdateRequest) SetScope(v string)`

SetScope sets Scope field to given value.

### HasScope

`func (o *AdminAgentLimitsUpdateRequest) HasScope() bool`

HasScope returns a boolean if a field has been set.

### GetWindow

`func (o *AdminAgentLimitsUpdateRequest) GetWindow() string`

GetWindow returns the Window field if non-nil, zero value otherwise.

### GetWindowOk

`func (o *AdminAgentLimitsUpdateRequest) GetWindowOk() (*string, bool)`

GetWindowOk returns a tuple with the Window field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetWindow

`func (o *AdminAgentLimitsUpdateRequest) SetWindow(v string)`

SetWindow sets Window field to given value.

### HasWindow

`func (o *AdminAgentLimitsUpdateRequest) HasWindow() bool`

HasWindow returns a boolean if a field has been set.

### GetMaxCount

`func (o *AdminAgentLimitsUpdateRequest) GetMaxCount() int32`

GetMaxCount returns the MaxCount field if non-nil, zero value otherwise.

### GetMaxCountOk

`func (o *AdminAgentLimitsUpdateRequest) GetMaxCountOk() (*int32, bool)`

GetMaxCountOk returns a tuple with the MaxCount field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMaxCount

`func (o *AdminAgentLimitsUpdateRequest) SetMaxCount(v int32)`

SetMaxCount sets MaxCount field to given value.

### HasMaxCount

`func (o *AdminAgentLimitsUpdateRequest) HasMaxCount() bool`

HasMaxCount returns a boolean if a field has been set.

### SetMaxCountNil

`func (o *AdminAgentLimitsUpdateRequest) SetMaxCountNil(b bool)`

 SetMaxCountNil sets the value for MaxCount to be an explicit nil

### UnsetMaxCount
`func (o *AdminAgentLimitsUpdateRequest) UnsetMaxCount()`

UnsetMaxCount ensures that no value is present for MaxCount, not even an explicit nil
### GetMaxAmount

`func (o *AdminAgentLimitsUpdateRequest) GetMaxAmount() string`

GetMaxAmount returns the MaxAmount field if non-nil, zero value otherwise.

### GetMaxAmountOk

`func (o *AdminAgentLimitsUpdateRequest) GetMaxAmountOk() (*string, bool)`

GetMaxAmountOk returns a tuple with the MaxAmount field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMaxAmount

`func (o *AdminAgentLimitsUpdateRequest) SetMaxAmount(v string)`

SetMaxAmount sets MaxAmount field to given value.

### HasMaxAmount

`func (o *AdminAgentLimitsUpdateRequest) HasMaxAmount() bool`

HasMaxAmount returns a boolean if a field has been set.

### SetMaxAmountNil

`func (o *AdminAgentLimitsUpdateRequest) SetMaxAmountNil(b bool)`

 SetMaxAmountNil sets the value for MaxAmount to be an explicit nil

### UnsetMaxAmount
`func (o *AdminAgentLimitsUpdateRequest) UnsetMaxAmount()`

UnsetMaxAmount ensures that no value is present for MaxAmount, not even an explicit nil
### GetCurrency

`func (o *AdminAgentLimitsUpdateRequest) GetCurrency() string`

GetCurrency returns the Currency field if non-nil, zero value otherwise.

### GetCurrencyOk

`func (o *AdminAgentLimitsUpdateRequest) GetCurrencyOk() (*string, bool)`

GetCurrencyOk returns a tuple with the Currency field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCurrency

`func (o *AdminAgentLimitsUpdateRequest) SetCurrency(v string)`

SetCurrency sets Currency field to given value.

### HasCurrency

`func (o *AdminAgentLimitsUpdateRequest) HasCurrency() bool`

HasCurrency returns a boolean if a field has been set.

### SetCurrencyNil

`func (o *AdminAgentLimitsUpdateRequest) SetCurrencyNil(b bool)`

 SetCurrencyNil sets the value for Currency to be an explicit nil

### UnsetCurrency
`func (o *AdminAgentLimitsUpdateRequest) UnsetCurrency()`

UnsetCurrency ensures that no value is present for Currency, not even an explicit nil
### GetOnExceed

`func (o *AdminAgentLimitsUpdateRequest) GetOnExceed() string`

GetOnExceed returns the OnExceed field if non-nil, zero value otherwise.

### GetOnExceedOk

`func (o *AdminAgentLimitsUpdateRequest) GetOnExceedOk() (*string, bool)`

GetOnExceedOk returns a tuple with the OnExceed field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetOnExceed

`func (o *AdminAgentLimitsUpdateRequest) SetOnExceed(v string)`

SetOnExceed sets OnExceed field to given value.

### HasOnExceed

`func (o *AdminAgentLimitsUpdateRequest) HasOnExceed() bool`

HasOnExceed returns a boolean if a field has been set.

### GetEnabled

`func (o *AdminAgentLimitsUpdateRequest) GetEnabled() bool`

GetEnabled returns the Enabled field if non-nil, zero value otherwise.

### GetEnabledOk

`func (o *AdminAgentLimitsUpdateRequest) GetEnabledOk() (*bool, bool)`

GetEnabledOk returns a tuple with the Enabled field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEnabled

`func (o *AdminAgentLimitsUpdateRequest) SetEnabled(v bool)`

SetEnabled sets Enabled field to given value.

### HasEnabled

`func (o *AdminAgentLimitsUpdateRequest) HasEnabled() bool`

HasEnabled returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


