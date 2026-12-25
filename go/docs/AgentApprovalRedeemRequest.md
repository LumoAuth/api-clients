# AgentApprovalRedeemRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**CallSha256** | Pointer to **string** | Digest of the exact call that is about to run: lower-case hex SHA-256 of the RFC 8785 canonical JSON of {\&quot;arguments\&quot;: &lt;arguments object&gt;, \&quot;name\&quot;: &lt;tool or action name&gt;}. Required when the approval is bound to a call. | [optional] 
**Amount** | Pointer to **string** | Amount of the call that is about to run. Required when the approval carries an amount and is not bound to a call. | [optional] 
**Currency** | Pointer to **string** |  | [optional] 

## Methods

### NewAgentApprovalRedeemRequest

`func NewAgentApprovalRedeemRequest() *AgentApprovalRedeemRequest`

NewAgentApprovalRedeemRequest instantiates a new AgentApprovalRedeemRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAgentApprovalRedeemRequestWithDefaults

`func NewAgentApprovalRedeemRequestWithDefaults() *AgentApprovalRedeemRequest`

NewAgentApprovalRedeemRequestWithDefaults instantiates a new AgentApprovalRedeemRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetCallSha256

`func (o *AgentApprovalRedeemRequest) GetCallSha256() string`

GetCallSha256 returns the CallSha256 field if non-nil, zero value otherwise.

### GetCallSha256Ok

`func (o *AgentApprovalRedeemRequest) GetCallSha256Ok() (*string, bool)`

GetCallSha256Ok returns a tuple with the CallSha256 field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCallSha256

`func (o *AgentApprovalRedeemRequest) SetCallSha256(v string)`

SetCallSha256 sets CallSha256 field to given value.

### HasCallSha256

`func (o *AgentApprovalRedeemRequest) HasCallSha256() bool`

HasCallSha256 returns a boolean if a field has been set.

### GetAmount

`func (o *AgentApprovalRedeemRequest) GetAmount() string`

GetAmount returns the Amount field if non-nil, zero value otherwise.

### GetAmountOk

`func (o *AgentApprovalRedeemRequest) GetAmountOk() (*string, bool)`

GetAmountOk returns a tuple with the Amount field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAmount

`func (o *AgentApprovalRedeemRequest) SetAmount(v string)`

SetAmount sets Amount field to given value.

### HasAmount

`func (o *AgentApprovalRedeemRequest) HasAmount() bool`

HasAmount returns a boolean if a field has been set.

### GetCurrency

`func (o *AgentApprovalRedeemRequest) GetCurrency() string`

GetCurrency returns the Currency field if non-nil, zero value otherwise.

### GetCurrencyOk

`func (o *AgentApprovalRedeemRequest) GetCurrencyOk() (*string, bool)`

GetCurrencyOk returns a tuple with the Currency field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCurrency

`func (o *AgentApprovalRedeemRequest) SetCurrency(v string)`

SetCurrency sets Currency field to given value.

### HasCurrency

`func (o *AgentApprovalRedeemRequest) HasCurrency() bool`

HasCurrency returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


